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

The decisions cover the state file, the status report, request IDs, agent access, module structure, write safety, locking, symbolic links, and test directories.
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
| WFST-AR-00026 | State-changing commands on one application run one after the other | [Persistence](REQUIREMENTS.md#persistence) |
| WFST-AR-00027 | An ended process does not block the next command | [Persistence](REQUIREMENTS.md#persistence) |
| WFST-AR-00028 | Items stored in the order recorded | [Persistence](REQUIREMENTS.md#persistence) |
| WFST-AR-00029 | Increments stored in the order first named | [Persistence](REQUIREMENTS.md#persistence) |
| WFST-AR-00031 | Arguments treated as data | [Security](REQUIREMENTS.md#security) |
| WFST-AR-00033 | Identifier format and length | [Security](REQUIREMENTS.md#security) |
| WFST-AR-00034 | Text length and character set | [Security](REQUIREMENTS.md#security) |
| WFST-AR-00039 | No symbolic link for the `docs` directory, the state file, or the status report | [Security](REQUIREMENTS.md#security) |
| WFST-AR-00040 | Load and write without change gives a byte-identical file | [Persistence](REQUIREMENTS.md#persistence) |
| WFST-AR-00049 | Request IDs stored with command and output | [Persistence](REQUIREMENTS.md#persistence) |
| WFST-AR-00054 | Every value is a named flag | [Command interface](REQUIREMENTS.md#command-interface) |
| WFST-AR-00071 | Refused value that is not a path cut to 64 characters | [Security](REQUIREMENTS.md#security) |
| WFST-AR-00081 | Every scenario with a tool command has a passing automated test | [Build and quality](REQUIREMENTS.md#build-and-quality) |
| WFST-AR-00089 | Files written only inside the application | [Security](REQUIREMENTS.md#security) |
| WFST-AR-00090 | Files read only inside the application, other than the import file | [Security](REQUIREMENTS.md#security) |
| WFST-AR-00094 | Paths shown in full in refusal messages, the import file included | [Security](REQUIREMENTS.md#security) |
| WFST-AR-00098 | Only control and invisible characters escaped in refusal messages | [Security](REQUIREMENTS.md#security) |
| WFST-AR-00117 | HTTP-style status code by refusal kind | [Command interface](REQUIREMENTS.md#command-interface) |
| WFST-AR-00153 | Tests write only inside a private test directory that the test created | [Build and quality](REQUIREMENTS.md#build-and-quality) |
| WFST-AR-00156 | Test directory path that no other local user can create first | [Build and quality](REQUIREMENTS.md#build-and-quality) |
| WFST-FR-00003 | Repeated request ID with the same command changes nothing | [Restart safety](REQUIREMENTS.md#restart-safety) |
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
| DD-008 | Exclusive lock on the `docs` directory | Accepted | 2026-11-29 | [DD-008](#dd-008-exclusive-directory-lock) |
| DD-009 | Symbolic links refused | Accepted | 2026-11-29 | [DD-009](#dd-009-symbolic-links-refused) |
| DD-010 | HTTP-style status by refusal kind | Accepted | 2026-11-30 | [DD-010](#dd-010-http-style-status-mapping) |
| DD-011 | Command flags | Accepted | 2026-11-30 | [DD-011](#dd-011-command-flags) |
| DD-012 | Separate CI workflow for devtools | Accepted | 2026-12-02 | [DD-012](#dd-012-separate-ci-workflow) |
| DD-013 | Allow-list guard hooks for agent Bash and plan state files | Accepted | 2026-12-02 | [DD-013](#dd-013-allow-list-guard-hooks) |
| DD-014 | Requirement status change checked after the replacement rules | Accepted | 2026-12-03 | [DD-014](#dd-014-requirement-status-change-check-order) |
| DD-015 | Private test directories | Accepted | 2026-12-03 | [DD-015](#dd-015-private-test-directories) |
| DD-016 | Covering tasks on the coverage line | Accepted | 2026-12-03 | [DD-016](#dd-016-covering-tasks-on-the-coverage-line) |
| DD-017 | Exit status 2 tests fail without proof | Accepted | 2026-12-03 | [DD-017](#dd-017-exit-status-2-tests-fail-without-proof) |
| DD-018 | Status report write failure verified by inspection | Accepted | 2026-12-03 | [DD-018](#dd-018-status-report-write-failure-verified-by-inspection) |
| DD-019 | Tool image runs refused without a non-root user | Accepted | 2026-12-03 | [DD-019](#dd-019-tool-image-runs-refused-without-a-non-root-user) |
| DD-020 | Scenario table checked against test sources | Accepted | 2026-12-04 | [DD-020](#dd-020-scenario-table-checked-against-test-sources) |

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
- WFST-AR-00028
- WFST-AR-00029
- WFST-AR-00040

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
- Record types follow a fixed order: increments, requirements, stories, tasks, questions, answers, findings, requests.
  - Requirements come before stories and tasks, because tasks name the requirements they cover.
  - Questions come before answers, because answers close questions.
  - Findings come after answers, because a finding names a task or story but no plan item names a finding.
  - Request records come last, because they describe commands, not plan items.
- A finding record holds the finding ID, reporting agent, item, location, finding text, date, status, and at most one reason: the close reason of a closed finding, or the reopen reason of a reopened finding, WFST-FR-00160 and WFST-AR-00088.
  - The record keeps only the latest reason, not a history; the git history of the state file shows earlier closes and reopens.
- A request record holds the request ID, the normalized command as a list value, and the standard output of the first run as a text value, WFST-AR-00049.
  - The output keeps its line feeds escaped as `\n`, so the record stays on one line.
- Within each record type, records follow the order the items were added, and increments the order they were first named.
  - Plan order is derived from the order added, so writing in plan order would change the plan order after a reload, WFST-AR-00028 and WFST-AR-00029.
- The status report escapes only backslashes and line feeds, WFST-AR-00038, not commas, because the report has no lists to separate.
- Plan approval has no record; the tool derives the approval on load from the recorded answers, WFST-FR-00126.
- A state file that the tool loads and writes again without a change is byte-identical, WFST-AR-00040.
- The tool refuses a state file it cannot read and never repairs it, WFST-AR-00019, WFST-AR-00021 to WFST-AR-00023.
- A missing state file is an empty plan; the first accepted change creates the file, WFST-AR-00016 to WFST-AR-00018.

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
Changed on 2026-12-02 by product owner decision 1 of 2026-12-02: the ID is built from the plan revision.

### DD-003 Context

An agent can run again with its original input after a stop or a restart.
A repeated state change must change nothing, and must return the output of its first run.

### DD-003 Drivers

- WFST-FR-00003
- WFST-FR-00004
- WFST-FR-00195
- WFST-FR-00196

### DD-003 Options

| Option | Pros | Cons |
| --- | --- | --- |
| Caller builds the ID | A restart rebuilds the same ID from the same input; no extra command | Callers must follow one naming rule |
| Tool hands out the ID | Tool controls uniqueness | Extra command; the caller must persist the ID, which is the state the tool exists to hold |

### DD-003 Decision

The caller builds each request ID as `<caller>-r<revision>`, for example `orchestrator-r7`, from the plan revision that the `revision` command prints just before the change.

### DD-003 Rationale

Every accepted change raises the plan revision by one, and a replay, a refused command, and a read-only command leave it unchanged, so the same revision names the same pending change.
One revision for the whole plan is enough, because agents change the plan one at a time.

### DD-003 Consequences

- The request log stores each applied request ID with the normalized command and its standard output, WFST-AR-00049.
- The tool refuses a known request ID sent with a different normalized command, so a naming clash cannot hide a change, WFST-FR-00004.
- The normalized command keeps the order of the arguments, so a restart must rebuild the command with its flags in the same order.
- The agent prompts state the naming rule.
- A resend with the ID built before a crash replays the first run; after the change, the revision has moved on, so the next change gets a new ID.
- A second change sent with the same ID, without reading the revision again, clashes with the first and is refused with 409, WFST-FR-00004.
- The caller, `--by`, is part of the normalized command, so a replay with another caller is a 409 clash.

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

- One guard hook, `agent_bash_guard.sh` of DD-013, serves the orchestrator, the planner, and the architect.
- The tool treats every argument as data, but `--app` and `--file` are paths that reach the file system, so the guard of DD-013 refuses one that is empty, absolute, starts with `-`, or has a `..` component, WFST-AR-00133.

## DD-005: Library with Thin Binary

### DD-005 Status

Accepted on 2026-11-27 by the product owner.

### DD-005 Context

Every rule needs a unit test, and every scenario needs an automated test.

### DD-005 Drivers

- WFST-AR-00001
- WFST-AR-00081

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
- WFST-AR-00071
- WFST-AR-00094
- WFST-AR-00098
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
- One shared function escapes and shortens a refused value for every refusal message, which meets WFST-AR-00071 and WFST-AR-00098.
- The escape covers only control and invisible characters, Unicode categories Cc, Cf, Zl, and Zp, and the backslash, so quotes and apostrophes in a path show as typed.
  - Line feed, tab, and carriage return are written `\n`, `\t`, and `\r`, other escaped characters `\u{...}`, and the backslash `\\`, so a value that holds the literal text `\u{1b}` cannot pass for an escaped character.
- A path in a refusal message is escaped but not shortened, WFST-AR-00094.

## DD-007: Temporary File and Rename

### DD-007 Status

Accepted on 2026-11-27 by the product owner.

### DD-007 Context

A process can stop in the middle of a write.

### DD-007 Drivers

- WFST-AR-00012
- WFST-AR-00089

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

## DD-008: Exclusive Directory Lock

### DD-008 Status

Accepted on 2026-11-29 as a design choice of the main session; not a product owner decision.

### DD-008 Context

The orchestrator and the planner can run commands on the same application at the same time.
Two commands that each load, change, and write the state file would lose one change.

### DD-008 Drivers

- GEDT-AR-00032
- WFST-AR-00012
- WFST-AR-00026
- WFST-AR-00027

### DD-008 Options

| Option | Pros | Cons |
| --- | --- | --- |
| Exclusive lock on the `docs` directory | Standard library only; the operating system releases the lock when a process dies; no extra file | Advisory: only processes that take the lock are serialized |
| Lock file created with `create_new` | Visible in the directory | A dead process leaves the file behind, so a stale lock needs a repair rule |
| No lock | No code | Lost updates when commands overlap |

### DD-008 Decision

Every command that changes the state opens the `docs` directory of the application and takes an exclusive lock on it with `File::lock` before it reads the state file, and holds the lock until it has written the state file and the status report.
Read-only commands take no lock.

### DD-008 Rationale

The operating system releases the lock when the process ends, so a crash never leaves a stale lock, which meets WFST-AR-00027 without a repair rule.
Read-only commands need no lock, because every write replaces the state file and the status report by rename, DD-007, so a reader always sees a complete file.

### DD-008 Consequences

- A second state-changing command waits until the first command releases the lock.
- The lock wait has no timeout, confirmed by the product owner on 2026-11-29.
  - A command takes milliseconds, so a long wait means a stuck process.
  - Stopping the stuck process frees the lock.
- `File::lock` needs Rust 1.89 or later in the tool image.
- Only the tool takes the lock; DD-002 and DD-004 keep every other writer away from the state file.

## DD-009: Symbolic Links Refused

### DD-009 Status

Accepted on 2026-11-29 as a design choice of the main session; not a product owner decision.

### DD-009 Context

A symbolic link at the `docs` directory, the state file, or the status report would let the tool read or write a file outside the application directory.

### DD-009 Drivers

- WFST-AR-00039
- WFST-AR-00089
- WFST-AR-00090
- WFST-AR-00092

### DD-009 Options

| Option | Pros | Cons |
| --- | --- | --- |
| Refuse a link, checked with `symlink_metadata`, then compare the device and inode of the opened handle with the path | Standard library only; detects a link swapped in between the check and the open | Two metadata reads per path |
| Open with `O_NOFOLLOW` | One system call | Covers only the last path component, and adds nothing over the device and inode check, which already refuses a swapped link at no extra platform cost |
| Resolve the link and check that the target is inside the application | Allows links that stay inside | More paths to check; a target can change after the check |

### DD-009 Decision

Refuse a `docs` directory, a state file, or a status report that is a symbolic link, checked with `symlink_metadata` before the open, and confirm after the open that the handle has the same device and inode as the path.

### DD-009 Rationale

Refusing every link is simpler to test than judging link targets, and the second check closes the gap between check and open without a new dependency.

### DD-009 Consequences

- The tool checks the `docs` directory, the state file, and the status report when it opens the workspace of the application, before any read or write and before the lock of DD-008, in every command, WFST-AR-00046.
- The application directory itself may be a symbolic link, because the caller names it in the command.
- `save` checks the `docs` directory against the locked handle again before it stages the new files and again before the first rename.
- Accepted risk: a `docs` directory swapped between the last check of `save` and a rename is not detected, because the standard library has no rename relative to a directory handle.
- The temporary files of DD-007 are created with `create_new`, so the tool never follows a link at their path.
- `open_checked` in `src/files.rs` opens every file for reading, the import file included, with `O_NONBLOCK` through `OpenOptionsExt::custom_flags`.
  - A FIFO swapped in between the regular-file check and the open opens at once, and the device and inode check then refuses it, so a hung open cannot keep the lock of DD-008 held.
  - The flag value, 0o4000 on x86_64 Linux, is hard-coded, because the standard library names no constant and DD-001 allows no dependency.
  - The hard-coded value is valid because Linux is the only supported platform, GEDT-AR-00049.

## DD-010: HTTP-Style Status Mapping

### DD-010 Status

Accepted on 2026-11-30: the codes 400, 404, 409, 422, and 500 and the exit status classes are product owner decision 5; the kind-to-code mapping below, 403, and 202 are architect choices.

### DD-010 Context

Agents read the exit status and the first line of standard error to decide the next action.
The product owner chose exit statuses and status lines that follow the HTTP status classes.

### DD-010 Drivers

- WFST-AR-00006, WFST-AR-00008, WFST-AR-00009
- WFST-AR-00050
- WFST-AR-00052
- WFST-AR-00053
- WFST-AR-00117
- WFST-AR-00162, WFST-AR-00163

### DD-010 Options

| Option | Pros | Cons |
| --- | --- | --- |
| One code per refusal kind, few kinds | Short table; an agent acts on the kind, not the rule | The code does not name the exact rule; the reason text does |
| One code per refusal rule | Exact | Dozens of codes that agents must learn |

### DD-010 Decision

Map each refusal kind to one status code and one exit status.

| Kind | Examples | Status line | Exit |
| --- | --- | --- | --- |
| Broken state file or import file | WFST-AR-00019, WFST-AR-00021, WFST-AR-00022, WFST-AR-00041, WFST-AR-00044, WFST-AR-00048, WFST-AR-00067, WFST-AR-00095, WFST-AR-00096; import file content, WFST-FR-00183, WFST-FR-00186, WFST-FR-00190 | `422 Unprocessable Content` | 4 |
| Invalid arguments | Unknown command, subcommand, or flag; missing required flag; repeated single-value flag; value that breaks WFST-AR-00033 or WFST-AR-00034; unknown kind, state, status, or result; duplicate list item, WFST-FR-00070 to WFST-FR-00074; missing request ID, WFST-FR-00002; request ID on a read-only command; approval marker on another key, WFST-FR-00127; ID `plan`, WFST-FR-00128; empty `--app` value, WFST-AR-00073; import file path with a control or invisible character, WFST-FR-00194; a normalized command that would break the request log, WFST-AR-00097 | `400 Bad Request` | 4 |
| Item or path not found | Unknown story, task, requirement, or pending question named by the command or by one of its lists; a task increment that no story names, WFST-FR-00117; missing `docs` directory, WFST-AR-00042 | `404 Not Found` | 4 |
| Rule of the state machine | Task transition, dependency or plan approval guard, ID already used, story or requirement state rule, item key mismatch, request ID clash, WFST-FR-00004 | `409 Conflict` | 4 |
| Saved, report or sync failed | State file saved; status report write or directory sync failed | `202 Accepted` | 2 |
| Symbolic link, replaced file, or caller not allowed | Caller that may not change the state, WFST-FR-00198; symbolic link, WFST-AR-00039; file that is not a regular file, WFST-AR-00068; `docs` directory replaced during the command, WFST-AR-00070 | `403 Forbidden` | 4 |
| System error | Read, write, lock, or sync failure before the state file is saved | `500 Internal Server Error` | 5 |

### DD-010 Rationale

An agent needs to know whether to fix its arguments, fix the plan, ask the product owner, or report a system problem, and the kinds map one to one onto those actions.
403 keeps a symbolic link, a file that is not a regular file, and a replaced `docs` directory apart from a broken state file, because the fix is in the file system, not in the file.

### DD-010 Consequences

- Every refusal type in `src/refusal.rs` declares its kind, so the mapping lives in one place.
- A command that breaks more than one rule is refused for the first broken rule in three stages, WFST-AR-00118:
  - Argument shape, 400: argument parsing, unknown command, `--request` present on a read-only command or absent on a change, unknown, repeated, or missing flags, a flag without a value, an empty `--app`, an empty or blank `--by`, a malformed request ID, and an argument that the request log cannot hold, `id::check_logged`.
    - Every check that needs no file is argument shape.
  - Caller, 403: a `--by` value other than `orchestrator`, `planner`, or `architect`.
  - Everything else, in this order: the application path and its files, 403 or 404; the state file, 422; the request log, 409 for a request ID clash; the values, 400; the named items and the rules of the state machine, 404 or 409, in the order each command checks them.
  - Values come after the state file, because `change` in `src/cli.rs` loads the state before `apply` parses each value, and an item exists only in the loaded state; only stages 1 and 2 must come first, so that no file is touched for a bad shape or a disallowed caller.
- The reason text after the status line names the rule and the item; every repeated value is escaped, WFST-AR-00098, a value that is not a path is cut at 64 characters, WFST-AR-00071, and a path is shown in full, WFST-AR-00094.

## DD-011: Command Flags

### DD-011 Status

Accepted on 2026-11-30 by the product owner with the command line plan; the table follows `command_flags` in `src/cli.rs`.

### DD-011 Context

Every value is a named flag, and a list repeats its flag, WFST-AR-00054.

### DD-011 Drivers

- WFST-AR-00054 to WFST-AR-00060

### DD-011 Options

| Option | Pros | Cons |
| --- | --- | --- |
| Positional values for the main item | Shorter commands | Order errors pass silently; product owner decision 1 rules it out |
| Named flags only | Each value is labeled; order of flags is free for parsing | Longer commands |

### DD-011 Decision

Every command other than `help` and `version` takes `--app`, and every state-changing command takes `--request` and `--by`.
A flag marked with `*` is a list and may repeat.

| Command | Required flags | Optional flags |
| --- | --- | --- |
| `acceptance record` | `--story`, `--result passed` or `--result failed` | `--test-file`* |
| `answer find` | `--item` | None |
| `answer record` | `--item`, `--agent`, `--question`, `--answer` | `--question-id`, `--approves-plan` |
| `finding close` | `--id`, `--reason` | None |
| `finding find` | `--location`, `--text` | None |
| `finding list` | None | None |
| `finding record` | `--agent`, `--item`, `--location`, `--text` | None |
| `finding reopen` | `--id`, `--reason` | None |
| `help` | None, and no `--app` | Command words, for example `help task add` |
| `import` | `--file` | None |
| `next` | None | None |
| `question add` | `--id`, `--item`, `--text`, `--option`* at least once, WFST-FR-00139, `--default` | None |
| `question list` | None | None |
| `report` | None | None |
| `req status` | `--id`, `--status` | `--replaced-by` |
| `revision` | None | None |
| `story add` | `--id`, `--increment` | `--depends`* |
| `story bring-back` | `--id`, `--increment` | None |
| `story defer` | `--id` | None |
| `story reopen` | `--id` | `--recheck`* |
| `story retire` | `--id` | None |
| `story show` | `--id` | None |
| `task add` | `--id`, `--story`, `--kind`, `--increment` | `--depends`*, `--done-when`*, `--covers`* |
| `task show` | `--id` | None |
| `task update` | `--id`, and at least one other flag, WFST-FR-00147 | `--depends`*, `--done-when`*, `--covers`*, `--clear-depends`, `--clear-done-when`, `--clear-covers`, `--changed-file`*, `--summary`*, `--finding`*, `--clear-findings` |
| `task state` | `--id`, `--to` | `--reason`, `--changed-file`*, `--summary`*, `--finding`*, `--clear-findings` |
| `version` | None, and no `--app` | None |

### DD-011 Rationale

One flag name per field keeps the command readable in a request log and in an agent prompt.

### DD-011 Consequences

- A missing `--increment` on `story bring-back` is refused under WFST-FR-00086 as a missing required flag.
- `--approves-plan` and the `--clear-` switches take no value.
- `--by` names the caller of a state-changing command: `orchestrator`, `planner`, or `architect`; any other value is `403 Forbidden`, and a missing, empty, or blank `--by` is `400 Bad Request`, like an empty `--app`, WFST-FR-00197 and WFST-FR-00198.
  - `--by` on a read-only command is an unknown flag, `400 Bad Request`, WFST-AR-00056.
  - The flag is `--by`, not `--agent`, because `finding record` and `answer record` use `--agent` for the reporting or asking agent.
  - The developer, tester, and reviewer run only read-only commands, by their prompts; `--by` makes an accidental change from them fail.
- `revision` writes `Revision: <n>`, the plan revision, WFST-FR-00196.
- An empty list is given by a `--clear-<list>` switch, because a repeated flag cannot express an empty list: `--clear-findings` on `task state`, and `--clear-depends`, `--clear-done-when`, and `--clear-covers` on `task update`.
  - A switch together with a value of the same list is refused with `400 Bad Request`, WFST-FR-00142 and WFST-FR-00146.
- `task update` changes only the lists it names; a move back to planned is a separate `task state` command, WFST-FR-00151.
- `task update` records task work, changed files with summaries and open findings, with the rules of `task state`, so a task that stays in progress can record tester defects, WFST-FR-00152.
- `help` and `version` take no flag; `--help`, `-h`, and `--version` given alone stand for the command, WFST-AR-00075 to WFST-AR-00079.
- `version` writes `Version: <crate version>`; `help` writes plain text for people, WFST-AR-00062.
- `finding record` is not refused for a finding already recorded: it records nothing new and writes the existing finding ID and status, so a second report is not an error and the agent learns the finding is known, WFST-FR-00165.
- `finding find` writes the matching finding ID and status, or `Finding: none`; `finding list` writes one tab-separated line per finding, WFST-FR-00162 and WFST-FR-00173.
- Closing or reopening an unknown finding is `404 Not Found`; closing a closed finding or reopening an open finding is `409 Conflict`, DD-010.
- `finding reopen` sets the status to open, drops the close reason, and stores the reopen reason; a later `finding close` drops the reopen reason, WFST-FR-00168 and WFST-FR-00174.
- `task show` and the status report label the open findings of a task `open review findings`; the flags `--finding` and `--clear-findings` keep their names, WFST-FR-00178.
- `import --file <path>` reads any regular file the caller names, inside or outside the application, and never writes it, WFST-AR-00090 to WFST-AR-00092.
  - The file uses the record format of DD-001, read leniently: fields in any order, empty fields left out, format version line required, WFST-FR-00181 and WFST-FR-00182.
  - The tool then writes the state file in its exact form and the status report; the plan approval follows from the imported answers, as on load.
  - A non-empty plan is `409 Conflict`; a missing import file is `404 Not Found`; a linked or irregular import file is `403 Forbidden`; any content problem, request records included, is `422 Unprocessable Content`, DD-010.
  - The output is `Imported: <n> stories, <n> tasks, <n> requirements, <n> answers, <n> questions, <n> findings`, then the next work answer.
- `help <command words>` writes only the usage line of that command, without the general usage line, WFST-AR-00077.
- The help text is generated from `command_flags`, the table the parser uses, so the help cannot drift from the commands, WFST-AR-00080.
- `--changed-file`, `--summary`, and `--finding` are accepted on every target state of `task state`, so one rule covers every transition.
- Output lines, with fields separated by tab characters; text holds no tab, WFST-AR-00034, so each line stays unambiguous:
  - A question: `Question: <ID or none>`, then `item: `, then `failed-passes: ` for the failed acceptance question only, then `text: `, a repeated `option: `, and `default: `.
  - A blocked item: `Blocked task: <ID>` or `Blocked story: <ID>`, then `waits: <reason>` or a repeated `depends on: <ID> <state>`.
  - A signal without data is a bare word line: `Plan waiting`, `Plan complete`.

## DD-012: Separate CI Workflow

### DD-012 Status

Accepted on 2026-12-02 by the product owner, decisions 1 and 2 of 2026-12-02.

### DD-012 Context

The tool needs the same supply-chain, format, lint, and test gates as `gui_editor`.
The `gui_editor` CI runs as a matrix in `.github/workflows/ci.yml`, whose structure `gui_editor/tests/test_build_pipeline_config.rs` and GEDT-AR-00025 and GEDT-AR-00030 fix.

### DD-012 Drivers

- WFST-AR-00099 to WFST-AR-00115

### DD-012 Options

| Option | Pros | Cons |
| --- | --- | --- |
| Join the `ci.yml` matrix | One workflow file | Changes the `gui_editor` CI structure, its structure tests, and two of its requirements |
| Separate `.github/workflows/devtools.yml` | `gui_editor` CI, tests, and requirements stay unchanged; runs only when the tool or its inputs change | A second workflow that repeats the shared steps |

### DD-012 Decision

Add `.github/workflows/devtools.yml` with one job in the pinned `gui_editor` tool image:

- Check the shared advisory exception list.
- Run `cargo audit` and `cargo deny` with the shared `gui_editor/deny.toml` on `devtools/Cargo.lock`, before any devtools code compiles.
- Run `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked`.
- On a pull request, run `devtools/check_version.sh <base ref>`, which applies the version rule of WFST-AR-00110 and exits 0, 1, or 2 as WFST-AR-00112 states.

### DD-012 Rationale

A separate workflow meets WFST-AR-00109 without touching a structure that other tests and requirements fix, and the shared image and policy files keep the gates identical.

### DD-012 Consequences

- The workflow runs on pushes and pull requests that change `devtools/**`, the tool image files, the shared policy files, or the workflow itself.
- A weekly schedule runs the workflow too, so a new advisory is reported without a devtools change, WFST-AR-00113.
- The version step checks out the full history, so the base branch is available, and passes the base branch through the environment, never into script text, WFST-AR-00114.
- The package version is 0.5.0 after Task-1 of 2026-12-03, WFST-FR-00204.
- `devtools/tests/build_workflow.rs` guards the conventions of `devtools.yml`: pinned actions, read-only permissions, no persisted credentials, the 60 minute timeout, and no expression in a run step, WFST-AR-00115.
- Actions are pinned by SHA, permissions are read-only, the checkout persists no credentials, and the job stops after 60 minutes.
- `devtools/Cargo.toml` declares `license = "Apache-2.0"`, so the cargo-deny license check passes, WFST-AR-00104.

## DD-013: Allow-List Guard Hooks

### DD-013 Status

Accepted on 2026-12-02 as a design choice of the main session for agent integration step 2; not a product owner decision.

### DD-013 Context

The orchestrator, the planner, and the architect change the plan through the tool from Bash, DD-004.
Their Bash must reach the tool and nothing else, and no agent may edit the state file or the status report by hand, DD-002.
The tool cannot tell which agent runs it, so `--by` alone is a self-declared label, DD-011.

### DD-013 Drivers

- GEDT-AR-00032
- GEDT-AR-00033
- WFST-AR-00119 to WFST-AR-00122
- WFST-AR-00124 to WFST-AR-00126
- WFST-AR-00128 to WFST-AR-00135
- WFST-AR-00137
- WFST-AR-00138

### DD-013 Options

| Option | Pros | Cons |
| --- | --- | --- |
| Block-list of dangerous shell patterns | Short | Misses an unknown expansion; bash and zsh differ |
| Allow-list tokenizer of plain words and single quotes | Nothing the shell could expand or chain passes; same result in bash and zsh | Some harmless commands are refused; callers must quote text with single quotes |
| One guard script per role | Simple per file | Three copies of the tokenizer to keep in step |
| One guard script with the role as argument | One tokenizer, one test suite | The role argument must come from the agent frontmatter, not the agent |

### DD-013 Decision

- `.claude/hooks/agent_bash_guard.sh <role>` runs as a PreToolUse hook on Bash from the frontmatter of the orchestrator, the planner, and the architect, and replaces `.claude/hooks/architect_bash_guard.sh`.
  - The hook fails closed with exit 2 on a missing `jq`, unparsable input, an unknown role, or an unset or relative `CLAUDE_PROJECT_DIR`.
  - The hook commands in the frontmatter end in `|| exit 2`, so a missing script or an unset project directory blocks too.
  - The guard reads the command without losing trailing line feeds, refuses a command that holds a NUL, and refuses a command longer than 16384 bytes before it tokenizes, because the tokenizer run time grows with the square of the length; free text is at most 2000 characters per value, WFST-AR-00128 and WFST-AR-00129.
  - The first word must be `$CLAUDE_PROJECT_DIR/devtools/target/release/planstatemachine`, an absolute path, so the working directory cannot swap in another program.
  - The tokenizer allows plain characters, letters, digits, and `_ . / : , + @ % -`; single-quoted strings with any character but `'`, line feeds included; and `\'` outside quotes, for the `'\''` idiom.
  - Outside quotes, the tokenizer blocks `=`, `$`, backquote, `;`, `&`, `|`, `<`, `>`, parentheses, braces, brackets, `*`, `?`, `~`, `#`, `!`, `"`, any other backslash, a tab, a line feed, and an unclosed quote.
    - `=` is blocked outside quotes, because bash `set -k` moves an unquoted `NAME=value` word into the program environment, and the zsh option `magicequalsubst` expands `=word`; a value that holds `=` is single-quoted.
  - The tokenizer also blocks a single quote directly after a closing single quote, as in `'a''b'`, because the zsh option `rcquotes` joins them into an apostrophe.
  - The values of `--app` and `--file` are paths, so the guard refuses one that is empty, absolute, starts with `-`, or has a `..` component, WFST-AR-00133; the Bash tool keeps the working directory inside the project, so a relative path stays inside it.
  - Each role may run only its own tool commands, plus `help`, `version`, and the read-only commands `next`, `revision`, `report`, `task show`, `story show`, `answer find`, `question list`, `finding find`, and `finding list`:
    - Orchestrator: `task state`, `task update`, `answer record`, `finding record`, and `acceptance record`, WFST-AR-00134.
    - Planner: `story add`, `story defer`, `story retire`, `story bring-back`, `story reopen`, `task add`, `task update`, `task state`, `question add`, and `import`, WFST-AR-00135.
    - Architect: `req status`, and `git show HEAD:<app>/docs/REQUIREMENTS.md`, WFST-AR-00124.
    - The per-role lists keep the product owner gates: the planner cannot approve a requirement with `req status` or the plan with `answer record --approves-plan`, Change-request-20.
  - Every `--by` word must be followed by the role name of the hook, which binds `--by` to the real agent for these three agents.
  - The orchestrator runs as the main session agent, so Claude Code applies its frontmatter hooks to the requests of every subagent it starts, WFST-AR-00137.
    - With the orchestrator role, the guard checks only a request without `agent_id` in the hook input, because Claude Code sets `agent_id` only for a subagent request, even in a `claude --agent` session.
    - A request whose `agent_type` is `architect`, `business-analyst`, `developer`, `planner`, `reviewer`, or `tester` passes this check; the planner and the architect still run the guard with their own role from their own frontmatter.
    - A subagent request with any other or no `agent_type` is blocked, and a hook input without `agent_id` is checked as the orchestrator's, so a missing field fails closed.
    - Before this rule, the developer and the tester were checked as the orchestrator and could not run their tests, as in the gui_editor run of Task-45.
- `.claude/hooks/plan_state_write_guard.sh` runs as a PreToolUse hook on Write, Edit, and NotebookEdit for every agent with those tools, and checks `file_path` and `notebook_path`, WFST-AR-00126, WFST-AR-00130, and WFST-AR-00131.
  - The guard resolves each path and the project directory with `realpath -m`, Linux per GEDT-AR-00049, to an absolute path without `.`, `..`, or repeated slashes, following the symbolic links of existing parts, so `devtools/./target`, `devtools//target`, and `devtools/src/../target` resolve before the match.
  - The guard blocks a path outside the project directory, such as `~/.zshenv`, which zsh sources before every Bash command.
  - Inside the project, the guard blocks a path with a component `.claude`, `.git`, `.idea`, or `.vscode`, a path under `devtools/target/`, and a file named `PLAN_STATE.txt`, `PLAN_STATUS.md`, `CLAUDE.md`, `CLAUDE.local.md`, `.mcp.json`, or `.envrc`, with names compared without case.
  - The guard fails closed on a missing `jq`, unparsable input, no path, a path that is not a string, not absolute, or holds a line feed or NUL, a path that cannot be resolved, an argument other than `docs-only`, and an unset or relative `CLAUDE_PROJECT_DIR`, WFST-AR-00131.
  - For the business-analyst, the architect, and the planner, the frontmatter passes `docs-only`, and the guard also blocks any path that is not `<app>/docs/<file path>` with `<app>` one directory directly under the project and `docs` matched with case, and any file name that does not end in `.md` or `.txt`, such as git metadata layouts and scripts, WFST-AR-00132.
    - These three agents write only user stories, requirements, design notes, running notes, and plan documents, so they cannot write source files, build scripts, `<app>/.cargo/config.toml`, or `.github/workflows/*` that run on someone else's build.
    - The developer and the tester keep the rules of WFST-AR-00126 only.
  - Agents never need to edit the guards, the agent definitions, the Claude settings, git configuration and hooks, or the tool binary; the product owner changes them from a main session without these hooks.
- `.claude/hooks/tests/guards_test.sh` holds allowed and blocked cases for each rule; CI runs it as a step on the host runner, because the tool image has no `jq`.

### DD-013 Rationale

An allow-list refuses everything the shell could expand, so a new shell feature cannot open a gap, and one script with a role argument keeps one tokenizer for all three agents.

### DD-013 Consequences

- Text arguments with spaces or other characters are single-quoted by the agent prompts.
- Known limit: the developer, the tester, and the reviewer have unrestricted Bash for cargo and git, so their read-only use of the tool rests on the prompt rule and the `--by` check, and the same Bash can write `PLAN_STATE.txt`.
- Known limit: the developer can change and rebuild the tool in `devtools`, and the orchestrator and the planner then run the rebuilt binary.
- Known limit: `devtools/build.rs` and other build scripts run on the next build; the developer and the tester may write them, because their work is code that runs anyway, and their Bash is unrestricted.
- Known limit: the guard resolves a symbolic link inside the project before `..`; if the Write tool cleaned up `..` as plain text first, such a path could resolve differently; the kernel resolves the path as the guard does, and the repository holds no symbolic links.
  - The same holds for the `--app` and `--file` rule of WFST-AR-00133: a symbolic link inside the project, for example a linked `<app>`, can point outside it.
  - Only the developer and the tester can create a link, and their Bash is already unrestricted, so a link gives no agent more access than it has.
- Known limit: the CI guard step runs `apt-get update` and installs zsh from the signed Ubuntu archive, unpinned, on every run, to compare the bash and zsh word split.
  - The step is accepted because the archive is signed, zsh runs only the test cases of the guard and never repository code, and a failed download fails the step instead of skipping the comparison.
- Known limit: Claude Code skips frontmatter hooks while the agent still runs in four cases: in an untrusted folder, under the policy `strictPluginOnlyCustomization` for hooks, for subagents with a Bash auto-mode classifier setting of "ask", and with `disableAllHooks`.
- Known limit: on a case-insensitive file system with Unicode folding, such as macOS APFS, a look-alike name such as `PLAN_ſTATE.txt` might open the state file; the tool targets Linux, GEDT-AR-00049.

## DD-014: Requirement Status Change Check Order

### DD-014 Status

Accepted on 2026-12-03 as a developer choice for Task-1; not a product owner decision.

### DD-014 Context

`req status` checks the replacement rules of WFST-FR-00052 and WFST-FR-00055 to WFST-FR-00057, and the status change table of WFST-FR-00204.
A command can break both, for example a requirement without a status set to superseded by itself.
Only the first refusal reaches the caller, so the check order decides the reason that the caller reads.

### DD-014 Drivers

- WFST-FR-00052
- WFST-FR-00055 to WFST-FR-00057
- WFST-FR-00204

### DD-014 Options

| Option | Pros | Cons |
| --- | --- | --- |
| Replacement rules first, then the status change | Argument errors come first; existing refusal reasons stay the same | A forbidden change with a broken replacement names the replacement first |
| Status change first, then the replacement rules | The state machine rule comes first | Changes the refusal reasons of existing commands and tests |

### DD-014 Decision

Check the replacement rules first, then the status change table of WFST-FR-00204.
A broken replacement rule and a forbidden status change are both `409 Conflict`, so the exit status and status line are the same either way.
An unknown replacement requirement is `404 Not Found`, so a forbidden change that names one is refused with 404.

### DD-014 Rationale

The replacement rules depend only on the command and the replacement, so the caller fixes them first; the order keeps every existing refusal reason unchanged.

### DD-014 Consequences

- `RequirementStatus::can_change` in `src/model.rs` holds the table of WFST-FR-00204, next to `TaskState::can_change_to`.
- A refused change prints `409 Conflict: requirement <ID> cannot change from <status> to <status>`, with `no status` for a requirement that is not stored yet.
- Superseded and retired are final, so a superseded requirement no longer clears its replacement ID.

## DD-015: Private Test Directories

### DD-015 Status

Accepted on 2026-12-03 as a developer choice for Task-16; not a product owner decision.

### DD-015 Context

The tests wrote synthetic data into predictable directories under the shared temporary directory, for example `devtools-cli-<pid>-<test>`.
The tests ignored the result of `remove_dir_all` and accepted a directory that already existed.
Another local user who created such a path first could control the directory that a test wrote into.

### DD-015 Drivers

- WFST-AR-00153 to WFST-AR-00156
- GEDT-AR-00032: test code in Rust only

### DD-015 Options

| Option | Pros | Cons |
| --- | --- | --- |
| Build temporary directory `CARGO_TARGET_TMPDIR`, random name from `/dev/urandom`, owner-only mode, non-recursive create | No new dependency; the parent belongs to the user who runs the tests; the random name also protects a group-writable target directory | Linux and Unix only, as the tool already is; integration tests only, because Cargo sets the variable only for them |
| Shared temporary directory, random name from a crate such as `tempfile`, owner-only mode | Common pattern; works for unit tests too | New dev-dependency through the WFST-AR-00101 advisory and license checks; the parent stays shared with every local user |
| Build temporary directory with a predictable name | Simplest | A group-writable target directory, as with umask 007, lets a group member create the path first |

### DD-015 Decision

Create every test directory with `create_test_dir` in `tests/cli_support/mod.rs`:

- The parent is `CARGO_TARGET_TMPDIR`, the temporary directory of the build in the target directory.
- The name is the prefix, the test name, and 128 random bits from `/dev/urandom` as 32 hexadecimal digits.
- `DirBuilder` with mode 0o700 creates the one directory without `recursive`, so any existing entry at the path, a symbolic link included, fails with `AlreadyExists`.
- The helper panics on any creation error, before the test writes a file.

### DD-015 Rationale

The build directory needs no new dependency, and the random name keeps the path unpredictable even when the target directory grants write access to a group.

### DD-015 Consequences

- `tests/persistence.rs` and `tests/version_rule.rs` declare `mod cli_support` for the helper.
- No unit test in `src` writes files; a unit test that needs files moves to `tests`, because `CARGO_TARGET_TMPDIR` is not set for unit tests.
- `tests/test_directories.rs` fails when a test source names the shared temporary directory, or when a file other than the helper names `CARGO_TARGET_TMPDIR`.
- A killed test process leaves its directory under `target/tmp`; `cargo clean` removes the directory.

## DD-016: Covering Tasks on the Coverage Line

### DD-016 Status

Accepted on 2026-12-03 as a developer choice for Task-6; not a product owner decision.

### DD-016 Context

WFST-AR-00139 requires the coverage of each approved requirement in the status report to list every task that covers the requirement, with its task state.
The report already writes one line per approved requirement with its implemented and verified state.
WFST-AR-00139 names every covering task, while WFST-FR-00046 and WFST-FR-00047 count only counted tasks, so retired tasks and tasks of retired stories appear in the list but not in the derived state.

### DD-016 Drivers

- WFST-AR-00025: requirements in ID order, tasks in plan order
- WFST-AR-00139
- WFST-AR-00157: coverage of each approved requirement, with its covering tasks, on one line, so that line-based tools such as grep and sed can process the report
- WFST-AR-00158: covering tasks in plan order
- WFST-STORY-00003-Criterion-6

### DD-016 Options

| Option | Pros | Cons |
| --- | --- | --- |
| Covering tasks appended to the coverage line, in plan order | One line per requirement stays; existing line prefixes stay the same; same order as the Tasks part | Long lines for a requirement with many tasks |
| Covering tasks appended to the coverage line, in task ID order | One line per requirement stays | Order differs from the Tasks part of the report |
| One nested bullet per covering task under the coverage line | Short lines | Breaks one line per item; a line-based tool loses the requirement of a task line |

### DD-016 Decision

Append `, covering tasks <task> <state>, ...` to the coverage line, in the plan order of the Tasks part, and `, covering tasks none` when no task covers the requirement.
List every task whose covers list names the requirement, retired tasks and tasks of retired stories included.

### DD-016 Rationale

The appended list keeps one line per requirement and the existing `- <requirement>: <implemented>, <verified>` prefix, so existing readers of the report keep working.

### DD-016 Consequences

- `src/report.rs` lists the covering tasks; `Plan::coverage` in `src/derive.rs` is unchanged.
- A retired or retired-story task shows on the coverage line, although the implemented and verified state ignores the task.
- Tests: `tests/requirement_coverage_tasks.rs` and `tests/covering_tasks_acceptance.rs`, named after WFST-AR-00139, WFST-AR-00157, and WFST-AR-00158.

## DD-017: Exit Status 2 Tests Fail Without Proof

### DD-017 Status

Accepted on 2026-12-03 as a tester choice for the WFST-STORY-00006 acceptance pass; stated as WFST-AR-00164 to WFST-AR-00166 under Change-request-22, product owner answer of 2026-12-03.
Changed on 2026-12-03 under Change-request-25, product owner answer "Option A": no test run as uid 0, WFST-AR-00171, so the skip filter of WFST-AR-00166 is retired and WFST-AR-00174 replaces WFST-AR-00165.
The change was accepted on 2026-12-03 by the product owner, answer "Approve all" at the requirement approval gate of WFST-AR-00171 to WFST-AR-00174.

### DD-017 Context

The exit status 2 tests of WFST-AR-00162 make the final directory sync fail by removing the read permission of the `docs` directory.
A process that bypasses file permissions, such as root or root in a rootless Docker container, cannot cause the failure.
The test then returned early and counted as passed, so a root run looked like proof of WFST-STORY-00006-Criterion-5.
The Rust test harness has no runtime skip.

### DD-017 Drivers

- WFST-AR-00052, WFST-AR-00053, WFST-AR-00162
- WFST-AR-00164, WFST-AR-00171, WFST-AR-00174
- WFST-STORY-00006-Criterion-5

### DD-017 Options

| Option | Pros | Cons |
| --- | --- | --- |
| Early return with a message on standard error | Root runs stay green | A root run counts as a pass without proof |
| Fail with a message that names the cause | No run counts as a pass without proof; a root run fails, which enforces WFST-AR-00171 | A local run as root cannot pass |
| Fail with a message that names the cause and a skip filter | No run counts as a pass without proof | The filter offers a root run, which WFST-AR-00171 rules out |
| Mark the tests `ignore` | Root runs stay green | The tests never run by default; `ignore` already means an open defect in `README.md` |

### DD-017 Decision

Fail the test, after the `docs` permission is restored, when the process can still read the `docs` directory, WFST-AR-00164.
The failure message names the cause, a run that bypasses file permissions, WFST-AR-00174, and offers no skip filter.

### DD-017 Rationale

A failure is the only option in which every pass is proof, and a run as uid 0 fails as a whole, so WFST-AR-00164 also guards WFST-AR-00171.

### DD-017 Consequences

- `run_with_failed_sync` in `tests/cli_support/mod.rs` fails the test through the guard `assert_sync_can_fail` instead of returning early.
- The failure message drops `--skip exit_2`, and every document that names `--skip exit_2` drops it.
- The tests run as a user other than uid 0 in every tool image run, DD-019.
- The permission tests of WFST-AR-00009 still return early as root; a root run fails through the tests of WFST-AR-00164, so no root run passes.

## DD-018: Status Report Write Failure Verified by Inspection

### DD-018 Status

Accepted on 2026-12-03 by the product owner, answer "Approve all" at the requirement approval gate of WFST-AR-00162, WFST-AR-00163, and WFST-AR-00167; proposed as an architect choice under Change-request-23.

### DD-018 Context

After the state file rename, `Workspace::save` in `src/files.rs` renames the staged status report, then syncs the `docs` directory, in the closure `finish`.
A test makes the sync fail through the `docs` permission, DD-017, but nothing makes the report rename fail without a race, because the checks of the `docs` directory run under the lock just before the save.

### DD-018 Drivers

- WFST-AR-00162, WFST-AR-00163
- WFST-AR-00167
- WFST-STORY-00006-Criterion-5

### DD-018 Options

| Option | Pros | Cons |
| --- | --- | --- |
| Fault seam in a build used only by the tests, for example a Cargo feature | The rename branch runs end to end in a test | Features unify across a build, so the seam can reach a release binary; a second build of the binary for the tests |
| Fault seam reachable through an environment variable or a flag | The rename branch runs end to end in a test | Any caller can make the tool fail a save on purpose; breaks WFST-AR-00167 |
| Inspection of the rename branch, with the sync failure tested end to end | No fault input in the tool; the shared error path is tested through the sync | A change that cuts the rename branch from exit status 2 passes the tests |

### DD-018 Decision

Verify WFST-AR-00163 by inspection and WFST-AR-00162 by test, and keep every fault seam out of the tool, WFST-AR-00167.

### DD-018 Rationale

The rename and the sync share one error path to exit status 2, so the sync test covers that path, and the inspection covers only the rename call.

### DD-018 Consequences

- Tests that cite WFST-AR-00007 move to WFST-AR-00162; the unit test of the `StateSavedReportFailed` message cites WFST-AR-00163.
- A review of a change to `Workspace::save` or `finish_save` in `src/cli.rs` checks the rename branch against WFST-AR-00163.

## DD-019: Tool Image Runs Refused Without a Non-Root User

### DD-019 Status

Accepted on 2026-12-03 by the product owner, answer "Approve all" at the requirement approval gate of WFST-AR-00171 to WFST-AR-00174, with the refusal of rootless Docker and of a host user with uid 0 stated in the gate question; proposed as an architect choice under Change-request-25, product owner answer "Option A".
Changed on 2026-12-03 under Change-request-26, from review finding Minor-1 of Task-20, product owner answer "Fail closed" recorded under Task-20: a failed engine query is refused.

### DD-019 Context

Every test run of the tool goes through `run_in_tool_image` in `gui_editor/container/tool_image.sh`, and `select_user_args` picks the container user.

- Podman: `--userns=keep-id`, so the tests run under the uid of the host user.
- Rootful Docker, used by CI: `--user $(id -u):$(id -g)`, so the tests run under the uid of the host user.
- Rootless Docker: no user flag, so the tests run as uid 0 inside the container, mapped to the host user.
  - Under rootless Docker, every container uid other than 0 maps to a subordinate uid of the host user, so a non-root test run writes files that do not belong to the host user.
- A host user with uid 0 gets uid 0 on every engine.
- Docker reports rootless mode only through the `name=rootless` entry of the security options of `docker info`.
  - When `info` fails, the script cannot tell rootful from rootless Docker.

The script belongs to `gui_editor`, GEDT-AR-00034; no GEDT requirement states the container user, and GEDT-AR-00051 allows rootless Docker and rootless podman on the development machine.

### DD-019 Drivers

- WFST-AR-00171 to WFST-AR-00173
- GEDT-AR-00034, GEDT-AR-00043, GEDT-AR-00051

### DD-019 Options

| Option | Pros | Cons |
| --- | --- | --- |
| Refuse rootless Docker and a host user with uid 0 | Files on the mounts belong to the host user; no new privilege or host setup; small change | A machine with only rootless Docker cannot run any tool image command until rootless podman is installed |
| Rootless Docker with a non-root `--user` and access control entries on the mount directories for the subordinate uid | Rootless Docker keeps working | Files belong to a subordinate uid, which breaks WFST-AR-00173; per-machine setup; the host user cannot change the owner back |
| Rootless Docker with a non-root `--user`, the mounts handed to the container user before the run and back after it | Files belong to the host user after a complete run | Two extra container steps as uid 0; an interrupted run leaves files of a subordinate uid on the host |
| Keep uid 0 under rootless Docker | No change | Breaks WFST-AR-00171; the product owner chose against it, "Option A" |

Options when `docker info` fails:

| Option | Pros | Cons |
| --- | --- | --- |
| Assume rootful Docker and pass `--user` | Runs on rootful Docker with a failing `info` | Under undetected rootless Docker, only the 755 permissions of the host directories keep WFST-AR-00173, not the script |
| Refuse with a message that names the cause | The script itself keeps WFST-AR-00173 | None in practice: rootful Docker with a failing `info` fails `run` too |

### DD-019 Decision

`select_user_args` refuses, with a message that names the cause and the supported engines, when the engine is rootless Docker or the host user has uid 0, WFST-AR-00172.
`select_user_args` also refuses, with a message that names the failed `docker info`, when `info` exits with a non-zero status, WFST-AR-00173; product owner answer "Fail closed".
Podman with `--userns=keep-id` and rootful Docker with `--user` stay as they are, which meets WFST-AR-00171 and WFST-AR-00173.
Docker output from a successful `info` without the `name=rootless` entry, `[]` included, counts as rootful Docker, because rootful Docker can report no security options.
The refusal applies to every command of the script, `build` included, because `select_user_args` serves every caller.

### DD-019 Rationale

Refusal is the only option that keeps every file on the mounts owned by the host user and grants no extra privilege.

### DD-019 Consequences

- `gui_editor` builds and tests on a machine with only rootless Docker stop until rootless podman is available; `CONTAINER_ENGINE=podman` selects it.
- The image check of `check_tool_image` runs without mounts and is not a test run, so its container user stays unchanged.
- A test of the script covers the refusal for rootless Docker and for uid 0, WFST-AR-00172.
- A test of the script covers the refusal after a failed `info`, WFST-AR-00173.
  - The `gui_editor` tests in `test_build_pipeline.sh` that expect `--user` after a failed `info` expect the refusal instead; GEDT-AR-00025 does not state the container user, so the changed tests cite WFST-AR-00173.

## DD-020: Scenario Table Checked Against Test Sources

### DD-020 Status

Accepted on 2026-12-04 as a developer choice for Task-13; not a product owner decision.

### DD-020 Context

WFST-AR-00144 needs a test that fails when the scenario table of `docs/proposed_statemachine_draft.md` holds a scenario that uses a tool command and that no automated test names.
`tests/scenarios.rs` listed the untested scenarios in a comment, which no test checked.
A Rust test cannot ask the test harness for the names of the tests in other test binaries.

### DD-020 Drivers

- WFST-AR-00144
- WFST-STORY-00007-Criterion-1, WFST-STORY-00007-Criterion-4
- GEDT-AR-00032: test code in Rust only

### DD-020 Options

| Option | Pros | Cons |
| --- | --- | --- |
| Read the test sources in `tests` and collect the `#[test]` functions | No new dependency; a renamed, removed, or ignored test shows as a gap | Line-based reading of Rust, so the attributes of a test function stay one per line directly above `fn` |
| List the test of each scenario in the check | Simple | A second list to keep in step, as the replaced comment was; a removed test goes unnoticed |
| Run `cargo test -- --list` from the check | Exact test names | A nested Cargo build inside the test run; slow and tied to the build directory |

### DD-020 Decision

`tests/scenario_table.rs` reads the scenario table and each `.rs` file directly in `tests`, and fails with one gap line per scenario that uses a tool command and that no running test names.

- A test names scenario `<id>` when its function name holds the word `scenario_<id>_`.
- A test marked `ignore` names no scenario.
- A Tool commands cell counts as no tool command only when the cell starts with `none`.
- A missing or malformed scenario table fails the check.

### DD-020 Rationale

Reading the sources needs no second list and no nested build, and every scenario test already follows the `scenario_<id>_` name.

### DD-020 Consequences

- A new scenario test keeps the `scenario_<id>_` name and keeps `#[test]` among the one-line attributes directly above `fn`.
- `tests/scenario_table.rs` leaves out its own source, because its synthetic sources name scenarios.
