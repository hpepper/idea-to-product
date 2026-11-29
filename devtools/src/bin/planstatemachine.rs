//! Workflow state tool for the idea-to-product agent workflow.
//!
//! Requirements: `devtools/docs/REQUIREMENTS.md`.
//! Design: `devtools/docs/proposed_statemachine_draft.md`, section Workflow state tool.

use std::process::ExitCode;

/// Exit status for a refused command, as WFST-AR-00003 requires a non-zero status.
const EXIT_REFUSED: u8 = 2;

fn main() -> ExitCode {
    let command = std::env::args_os().nth(1);
    match command {
        None => {
            eprintln!(
                "usage: planstatemachine <command> --app <application directory> [arguments]"
            );
            ExitCode::from(EXIT_REFUSED)
        }
        Some(name) => {
            eprintln!(
                "planstatemachine: command '{}' is not implemented yet",
                devtools::refusal::shown(&name.to_string_lossy())
            );
            ExitCode::from(EXIT_REFUSED)
        }
    }
}
