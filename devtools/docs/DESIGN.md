# Workflow State Tool Design Decisions

## Introduction

### Purpose

This document records the design decisions of the workflow state tool, the `planstatemachine` binary of the `devtools` crate.

### Vocabulary

- Record: One line of the state file that holds one item, for example one task.
- Request log: The part of the state file that holds each applied request ID with the output of its first run.
- State file: The file that holds the workflow state of one application.
- Status report: The generated, human-readable view of the state file.

### References

- [01_initial_charter.md](01_initial_charter.md): objectives O1 to O5.
- [REQUIREMENTS.md](REQUIREMENTS.md): requirements of the tool.
- [proposed_statemachine_draft.md](proposed_statemachine_draft.md): state machine, command set, and scenarios.

### Reading this document

Two organizational levels:

- Introduction (top)
  - Purpose - one sentence on the system and the decisions recorded.
  - Vocabulary - glossary of uncommon terms.
  - References - requirement documents and the state machine draft.
  - Overview - scope, decision drivers, and a decision log table.
- Decision sections (bulk)
  - One section per decision, same pattern: context, drivers, options, decision, rationale, consequences.

The command set lives in the state machine draft, section Workflow state tool.

### Overview

#### Design scope

The decisions cover the state file, the status report, request IDs, agent access, module structure, and write safety.
The decisions exclude the state machine rules, which the [state machine draft](proposed_statemachine_draft.md) and [REQUIREMENTS.md](REQUIREMENTS.md) define.

#### Decision drivers

| ID | Driver | Source |
| --- | --- | --- |
| GEDT-AR-00032 | Committed program code in Rust only | [gui_editor REQUIREMENTS.md](../../gui_editor/docs/REQUIREMENTS.md) |
| WFST-AR-00001 | One command per invocation | [Command interface](REQUIREMENTS.md#command-interface) |
| WFST-AR-00010 | Complete state in one file per application | [Persistence](REQUIREMENTS.md#persistence) |
| WFST-AR-00011 | Line-based diff shows each changed item | [Persistence](REQUIREMENTS.md#persistence) |
| WFST-AR-00012 | Interrupted write leaves old or new state | [Persistence](REQUIREMENTS.md#persistence) |
| WFST-AR-00014 | Status report regenerated after every change | [Persistence](REQUIREMENTS.md#persistence) |
| WFST-AR-00020 | Every scenario has a passing automated test | [Build and quality](REQUIREMENTS.md#build-and-quality) |
| WFST-AR-00030 | Files read and written only inside the application | [Security](REQUIREMENTS.md#security) |
| WFST-AR-00031 | Arguments treated as data | [Security](REQUIREMENTS.md#security) |
| WFST-AR-00033 | Identifier format and length | [Security](REQUIREMENTS.md#security) |
| WFST-AR-00034 | Text length and character set | [Security](REQUIREMENTS.md#security) |
| WFST-AR-00035 | Refused value escaped in refusal messages | [Security](REQUIREMENTS.md#security) |
| WFST-AR-00036 | Refused value cut to 64 characters | [Security](REQUIREMENTS.md#security) |
| WFST-FR-00001 | Repeated request ID changes nothing | [Restart safety](REQUIREMENTS.md#restart-safety) |
| WFST-FR-00021 | Criteria and clauses referred to by stable IDs | [Task state](REQUIREMENTS.md#task-state) |

#### Decision log

| ID | Title | Status | Date | Reference |
| --- | --- | --- | --- | --- |
| DD-001 | State file written with the standard library only | Accepted | 2026-11-27 | [DD-001](#dd-001-standard-library-state-file) |
| DD-002 | Status report in a separate file | Accepted | 2026-11-27 | [DD-002](#dd-002-separate-status-report) |
| DD-003 | Caller builds request IDs | Accepted | 2026-11-27 | [DD-003](#dd-003-caller-built-request-ids) |
| DD-004 | Orchestrator Bash guarded to the tool | Accepted | 2026-11-27 | [DD-004](#dd-004-guarded-orchestrator-bash) |
| DD-005 | Library crate with a thin binary | Accepted | 2026-11-27 | [DD-005](#dd-005-library-with-thin-binary) |
| DD-006 | Validated identifier and text types | Accepted | 2026-11-27 | [DD-006](#dd-006-validated-identifier-and-text-types) |
| DD-007 | Write through a temporary file and rename | Accepted | 2026-11-27 | [DD-007](#dd-007-temporary-file-and-rename) |

## DD-001: Standard Library State File

### DD-001 Status

Accepted on 2026-11-27 by the product owner, answer to Q1 of the state machine draft.

### DD-001 Context

The state file holds tasks, stories, requirements, answers, questions, findings, and the request log.
The repository allows only Rust and Bash, and every dependency passes a dependency gate.
The product owner reviews and commits the state file by hand, so a diff must be readable.

### DD-001 Drivers

- GEDT-AR-00032
- WFST-AR-00010
- WFST-AR-00011

### DD-001 Options

| Option | Pros | Cons |
| --- | --- | --- |
| Pinned serde with TOML or JSON | Short code; known format | Dependencies to gate; diffs of nested items span several lines |
| Standard library line format | No dependencies; one record per line gives clean diffs | About 200 lines of parser and writer code to test |

### DD-001 Decision

Write and read the state file with the Rust standard library only, in a line format with one record per line.

### DD-001 Rationale

The line format meets WFST-AR-00011 directly, and no dependency enters the supply chain.
The parser is small and fully covered by unit tests.

### DD-001 Consequences

- The state file is `<app>/docs/PLAN_STATE.txt`.
- The first line is `planstatemachine-state 1`, where the number is the format version.
- Each further line is one record: a record type, then fields as `key=value`, separated by tab characters.
- A value escapes backslash as `\\`, tab as `\t`, newline as `\n`, and comma as `\,`.
- A list value separates its items with unescaped commas, so a text item may hold a comma.
- Records follow a fixed order: plan, stories in plan order, tasks in plan order, requirements by ID, answers, questions, findings, request log.
- The tool refuses a state file with an unknown format version or an unknown record type.

## DD-002: Separate Status Report

### DD-002 Status

Accepted on 2026-11-27 by the product owner, answer to Q2 of the state machine draft.

### DD-002 Context

The planner writes plan content in `PLAN.md`.
The tool must regenerate a human-readable report after every change.

### DD-002 Drivers

- WFST-AR-00014

### DD-002 Options

| Option | Pros | Cons |
| --- | --- | --- |
| Generated section in `PLAN.md` | One file to read | Two writers in one file; a planner edit inside the markers is lost |
| Separate file | One writer per file; the tool rewrites the whole file | Readers open two files |

### DD-002 Decision

Generate the status report as `<app>/docs/PLAN_STATUS.md`, and never write `PLAN.md`.

### DD-002 Rationale

One writer per file keeps the ownership rule of the state machine draft, and a full rewrite needs no marker parsing.

### DD-002 Consequences

- `PLAN.md` links to `PLAN_STATUS.md`.
- The report starts with a line stating that the tool generates it and that it is not edited by hand.

## DD-003: Caller-Built Request IDs

### DD-003 Status

Accepted on 2026-11-27 by the product owner, answer to Q3 of the state machine draft.

### DD-003 Context

An agent can run again with its original input after a stop or a restart.
A repeated state change must change nothing, and must return the output of its first run.

### DD-003 Drivers

- WFST-FR-00001

### DD-003 Options

| Option | Pros | Cons |
| --- | --- | --- |
| Caller builds the ID | A restart rebuilds the same ID from the same input; no extra command | Callers must follow one naming rule |
| Tool hands out the ID | Tool controls uniqueness | Extra command; the caller must persist the ID, which is the state the tool exists to hold |

### DD-003 Decision

The caller builds each request ID from the agent, the item, the round, and the event, for example `orch-Task-12-round2-verified`.

### DD-003 Rationale

The ID follows from the input the caller already holds, so a restart needs no stored ID.

### DD-003 Consequences

- The request log stores each applied request ID with the command and its standard output.
- The tool refuses a known request ID sent with a different command, so a naming clash cannot hide a change.
- The agent prompts state the naming rule.

## DD-004: Guarded Orchestrator Bash

### DD-004 Status

Accepted on 2026-11-27 by the product owner, answer to Q4 of the state machine draft.

### DD-004 Context

Today every task state change costs a planner run, which objective O4 removes.
The orchestrator has no shell.

### DD-004 Drivers

- WFST-AR-00001
- WFST-AR-00031

### DD-004 Options

| Option | Pros | Cons |
| --- | --- | --- |
| Guarded Bash for the orchestrator | Meets O4; state changes take one command | A new shell tool; the guard hook must be strict |
| Planner runs only | No new tool access | O4 not met |

### DD-004 Decision

Give the orchestrator a Bash tool, and allow through a guard hook only the `planstatemachine` binary.

### DD-004 Rationale

O4 needs direct state changes, and a guard hook limits the new access to one binary that treats every argument as data.

### DD-004 Consequences

- A new hook `orchestrator_bash_guard.sh` refuses any command other than one `planstatemachine` invocation, with no shell operators, redirection, or substitution.
- The planner gets the same guard.
- The architect hook is extended to allow `planstatemachine req`.

## DD-005: Library with Thin Binary

### DD-005 Status

Accepted on 2026-11-27 by the product owner.

### DD-005 Context

Every rule needs a unit test, and every scenario needs an automated test.

### DD-005 Drivers

- WFST-AR-00001
- WFST-AR-00020

### DD-005 Options

| Option | Pros | Cons |
| --- | --- | --- |
| Library crate with a thin binary | Rules tested without a process; scenarios run against the same code | Two targets in one crate |
| Logic in the binary | One target | Tests must start a process for every rule |

### DD-005 Decision

Put the state machine in the `devtools` library crate, and keep `src/bin/planstatemachine.rs` to argument parsing, file access, and output.

### DD-005 Rationale

Rules and scenarios are tested in memory, and only the command line tests start a process.

### DD-005 Consequences

- Module `id`: validated identifier and text types, see DD-006.
- Module `model`: task, story, and requirement types with their states.
- Module `plan`: the plan and every state-changing operation, with all checks done before any change.
- Module `refusal`: the reason for each refused command.
- Later modules: `derive` for story, increment, and coverage state, `next` for the next work rule, `store` for the state file, and `report` for the status report.

## DD-006: Validated Identifier and Text Types

### DD-006 Status

Accepted on 2026-11-27 by the product owner.

### DD-006 Context

Arguments come from agents and end up in the state file, the status report, and error messages.
Story acceptance criteria and requirement clauses must be referred to by stable identifiers, never by their text.

### DD-006 Drivers

- WFST-AR-00011
- WFST-AR-00031
- WFST-AR-00033
- WFST-AR-00034
- WFST-AR-00035
- WFST-AR-00036
- WFST-FR-00021

### DD-006 Options

| Option | Pros | Cons |
| --- | --- | --- |
| Plain strings | Less code | Any value reaches the file and the report; text could stand in for an identifier |
| Validated types | Invalid input refused at the boundary; the type system keeps identifiers and text apart | One type per kind of value |

### DD-006 Decision

Parse every argument into a validated type at the boundary: one identifier type per kind of identifier, checked against WFST-AR-00033, and one text type, checked against WFST-AR-00034.

### DD-006 Rationale

The identifier alphabet holds no separator of the state file and no Markdown control character, so identifiers need no escaping.
Text without control characters cannot break a record or a report line.

### DD-006 Consequences

- A definition of done holds criterion identifiers only, which meets WFST-FR-00021.
- One shared function escapes and shortens a refused value for every refusal message, which meets WFST-AR-00035 and WFST-AR-00036.

## DD-007: Temporary File and Rename

### DD-007 Status

Accepted on 2026-11-27 by the product owner.

### DD-007 Context

A process can stop in the middle of a write.

### DD-007 Drivers

- WFST-AR-00012
- WFST-AR-00030

### DD-007 Options

| Option | Pros | Cons |
| --- | --- | --- |
| Temporary file, sync, rename | Rename within one directory is atomic on Linux | One extra file during the write |
| Write in place | Simple | An interrupted write leaves a broken file |

### DD-007 Decision

Write the new state to a temporary file in the same `docs` directory, sync it, then rename it over the state file.

### DD-007 Rationale

A rename within one directory replaces the file atomically, so a reader sees the old or the new state.

### DD-007 Consequences

- The temporary file is created with `create_new`, so the tool never follows or overwrites an existing file at that path.
- The status report is written the same way, after the state file.
