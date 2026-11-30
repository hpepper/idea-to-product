# Devtools

## Introduction

### Purpose

The `devtools` crate holds the workflow state tool, `planstatemachine`, which keeps the plan state of the idea-to-product agent workflow.
This guide shows how to build the tool, run its tests, and try the state machine.

### Vocabulary

- Increment: A release step of the plan, for example `MVP`; every story that is not deferred belongs to one increment.
- Gate line: An announcement, `Story done` or `Increment done`, that the orchestrator turns into a product owner confirmation.
- Next work: The answer that tells the orchestrator what to do next, for example `Hand off to developer` or `Plan waiting`.
- Plan approval: The product owner approval that the state machine requires before any task starts; the tool records it as a product owner answer with item key `plan`.
- Refusal: The reason the state machine gives when it does not apply a change; the plan stays unchanged.
- State machine: The rules for task, story, increment, and requirement states, in the `devtools` library.
- Story acceptance: A test and review pass over a whole story after its last task is done.

### References

- [01_initial_charter.md](docs/01_initial_charter.md): why the tool exists and its objectives.
- [DESIGN.md](docs/DESIGN.md): design decisions.
- [REQUIREMENTS.md](docs/REQUIREMENTS.md): requirements, with the IDs that the tests name.
- [proposed_statemachine_draft.md](docs/proposed_statemachine_draft.md): state diagrams, the planned command set, and the work items.

### Overview

The tool is written in Rust, edition 2024, with the standard library only.
The state machine is a library; the `planstatemachine` binary is a thin command line around it, see DD-005 in [DESIGN.md](docs/DESIGN.md).

Current status:

- Built: task state changes, story and increment state, story acceptance, requirement coverage, product owner answers and questions, plan order, the next work answer, and gate lines.
- Built as a library: the state file `docs/PLAN_STATE.txt` and the status report `docs/PLAN_STATUS.md`.
- Not built yet: request IDs and the commands of the binary, so nothing writes the files from the command line yet.
- The binary refuses every command until the command line work item is done.

#### Repository map

- `Cargo.toml`: crate manifest, with the `planstatemachine` binary.
- `docs/`: charter, requirements, design decisions, state machine draft, and running notes.
- `examples/walkthrough.rs`: a runnable walk of one story through the state machine.
- `src/bin/planstatemachine.rs`: the command line entry point.
- `src/derive.rs`: story state, increment done, and requirement coverage.
- `src/files.rs`: locking, reading, and atomic writing of the state file and the status report.
- `src/id.rs`: validated identifier and text types.
- `src/model.rs`: task, story, requirement, question, and answer types with their states.
- `src/next.rs`: plan order, the next work answer, and gate lines.
- `src/plan.rs`: the plan and every operation that changes it.
- `src/refusal.rs`: refusal reasons and their messages.
- `src/report.rs`: the status report text.
- `src/store.rs`: the state file format, with its consistency checks.
- `tests/`: integration tests, one file per subject, each test named after its requirement ID.

## Development environment

### Toolchain prerequisites setup

- Install Rust 1.85 or later, which supports edition 2024, with `rustup`.
- Install the `rustfmt` and `clippy` components: `rustup component add rustfmt clippy`.
- The crate has no dependencies, so the build needs no network access after the toolchain install.

### Local development loop

Run every command from the `devtools` directory.

- Build: `cargo build`.
- Format: `cargo fmt`.
- Lint: `cargo clippy --all-targets -- -D warnings`.
- Test: `cargo test`.

A change is ready for review when all four pass without warnings.

### Test environment

- Unit tests sit in the `#[cfg(test)]` module of each file in `src/`.
- Integration tests in `tests/` use the public library API only.
- Each integration test name starts with the requirement ID it verifies, for example `wfst_fr_00022_refuses_new_dependency_on_retired_task`.
- The tests need no network and no environment variables.
- Only `tests/persistence.rs` uses files: each test works in a fresh directory under the system temporary directory and removes it at the end.
  - One test starts the test binary again as a child process that holds the lock, then kills it, WFST-AR-00027.
- A test marked `ignore` proves an open defect; run it with `cargo test -- --ignored`, and remove the marker when the defect is fixed.

## Design decisions

See [DESIGN.md](docs/DESIGN.md).

## Development how to

### How to try the state machine

Run the walkthrough example: `cargo run --example walkthrough`.

The example builds one story with two tasks and prints each step as `ok` or `refused` with the reason.
The example shows these rules:

- A task cannot start before plan approval.
- A task cannot start before its dependencies are done.
- A story whose tasks are all done is ready for acceptance, not done.
- A passed acceptance makes the story done, the increment done, and the covered requirement verified.
- A done task cannot change state again.
- After each state line, the example prints the next work answer the orchestrator would receive.

To try other cases, edit `examples/walkthrough.rs` and run it again.
The operations are the public methods of `Plan` in `src/plan.rs`, `src/derive.rs`, and `src/next.rs`.
The gate lines come from `next::gate_lines`, which compares the plan before and after a change.

### How to run the command line

Run `cargo run --bin planstatemachine -- next`.

The binary prints that the command is not implemented yet and exits with status 2.
Status 2 is the exit status for every refused command.

### How to run the tests of one requirement

Pass the requirement ID in lower case as a filter: `cargo test wfst_fr_00026`.

Cargo runs every test whose name contains the filter, in all test files.
Run the tests of one file with `cargo test --test story_state`.

### How to see the refusal messages

Run the integration tests with output: `cargo test --test task_state -- --nocapture`.

Most tests assert on the refusal kind instead of printing it.
The walkthrough example prints the messages directly.

## Development troubleshooting

- `edition 2024 is unstable` or `feature edition2024 is required`: the toolchain is older than Rust 1.85; run `rustup update`.
- `cargo clippy` fails with a dead code error after you remove a test: delete the test helper that only the removed test used.
- `planstatemachine: command '...' is not implemented yet`: expected, see [How to run the command line](#how-to-run-the-command-line).
