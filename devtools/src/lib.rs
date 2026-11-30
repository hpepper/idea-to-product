//! Workflow state machine of the idea-to-product agent workflow.
//!
//! Requirements: `devtools/docs/REQUIREMENTS.md`.
//! Design decisions: `devtools/docs/DESIGN.md`.

pub mod cli;
pub mod derive;
pub mod files;
pub mod id;
pub mod model;
pub mod next;
pub mod plan;
pub mod refusal;
pub mod report;
pub mod store;
