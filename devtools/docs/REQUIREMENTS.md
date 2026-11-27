# Workflow State Tool Requirements

## Introduction

### Purpose

This document states the technical requirements of the workflow state tool, the `planstatemachine` binary of the `devtools` crate.
The requirements trace to the objectives of the [initial charter](01_initial_charter.md).

### Scope

- In scope:
  - The `planstatemachine` binary of the `devtools` crate.
  - The state file and the generated status report of each application.
  - Task, story, increment, requirement, decision, question, and finding state.
  - Moving the state of an existing plan into the tool.
- Out of scope:
  - Plan content such as MVP scope, increments, and risks.
  - Reading or writing `USER_STORIES.md`, `REQUIREMENTS.md`, or source code.
  - Running agents and talking to the product owner.
  - Git operations.

### Vocabulary

- Accepted command: A command the tool applies or answers.
- Agent workflow: The chain of agents routed by the orchestrator agent, described in the [state machine draft](proposed_statemachine_draft.md).
- Application: A sub-application of the repository with its own `docs` directory.
- Gate line: An output line, `Story done` or `Increment done`, that the orchestrator turns into a product owner gate.
- Item key: The stable identifier of the item a product owner answer settles, for example a task ID, a story ID, or a requirement ID.
- Next-step signal: One of the signals the planner emits in the agent workflow, for example `Hand off to developer`.
- Refused command: A command the tool does not apply, because the state machine does not allow it or its input is invalid.
- Request ID: An identifier that the caller sends with a state-changing command, so that a repeated command is recognized.
- SRS: Software Requirements Specification.
- State file: The file that holds the workflow state of one application.
- Status report: The generated, human-readable view of the state file.
- STS: Software Testing Specification.

### References

- [01_initial_charter.md](01_initial_charter.md): objectives O1 to O5.
- [proposed_statemachine_draft.md](proposed_statemachine_draft.md): state machine design, transition tables, and scenarios.
- [gui_editor/docs/REQUIREMENTS.md](../../gui_editor/docs/REQUIREMENTS.md): GEDT-AR-00032, GEDT-AR-00033, GEDT-AR-00049, and GEDT-AR-00053, which apply to every committed file of the repository.

### Overview

- **[Traceability matrix](#traceability-matrix):** charter objectives and the requirements that serve them.
- **[Architecture and interface overview](#architecture-and-interface-overview):** the tool between the agents and the files.
- **[Requirements](#requirements):** requirements grouped by subject.
- **[Interfaces](#interfaces):** command line, state file, and status report.
- **[Backwards compatibility](#backwards-compatibility):** existing plans.
- **[Feature interaction](#feature-interaction):** how agents use the tool.
- **[Requirements to be tested](#requirements-to-be-tested):** test obligations.

## Traceability matrix

| Objective | Requirements |
| --- | --- |
| O1 State machine rules enforced by code | WFST-AR-00030 to WFST-AR-00032, WFST-FR-00010 to WFST-FR-00042 |
| O2 Scenarios proven by automated tests | WFST-AR-00020 |
| O3 State that survives a restart or a new session | WFST-AR-00010 to WFST-AR-00015, WFST-FR-00043, WFST-FR-00044, WFST-FR-00050 to WFST-FR-00053, WFST-FR-00060, WFST-FR-00061 |
| O4 Agent runs spent only on recording a task state change | WFST-AR-00001 to WFST-AR-00005 |
| O5 Defects in workflow state handling found by an audit | WFST-AR-00020, WFST-FR-00001, WFST-FR-00002 |

## Architecture and interface overview

Agents on the left call the tool on the right; only the tool writes the state file and the status report.

```mermaid
flowchart LR
    subgraph AGENTS["Agents"]
        ORC["orchestrator"]
        PLN["planner"]
        ARC["architect"]
        DTR["developer, tester, reviewer"]
        BA["business-analyst"]
    end
    subgraph TOOL["planstatemachine"]
        CLI["command line"]
        SM["state machine"]
        STORE["state file"]
        REP["status report"]
    end
    ORC -->|"task state, next, record answer"| CLI
    PLN -->|"plan items, re-plan, decisions, migration"| CLI
    ARC -->|"requirement status"| CLI
    DTR -->|"read task, read decisions"| CLI
    BA -->|"reads"| REP
    CLI --> SM
    SM --> STORE
    SM --> REP
```

## Requirements

Priority values are Critical, Value adding, and Nice to have.
Every requirement traces to a charter objective; none traces to a user story, so all are Secondary requirements.

### Command interface

| ID | Requirement | Traces to | Priority | Verification |
| --- | --- | --- | --- | --- |
| WFST-AR-00001 | The tool shall run as a command-line program that takes one command and its arguments per invocation. | O4 | Critical | Test |
| WFST-AR-00002 | The tool shall take the application directory as an argument of every command. | O4 | Critical | Test |
| WFST-AR-00003 | The tool shall exit with status 0 after an accepted command, and with a non-zero status after a refused command. | O4 | Critical | Test |
| WFST-AR-00004 | When the tool refuses a command, the tool shall write the reason to standard error. | O4 | Critical | Test |
| WFST-AR-00005 | The tool shall write the result of every accepted command to standard output, as zero or more gate lines followed by one next-step signal or the requested data. | O4 | Critical | Test |

### Persistence

| ID | Requirement | Traces to | Priority | Verification |
| --- | --- | --- | --- | --- |
| WFST-AR-00010 | The tool shall keep the complete workflow state of an application in one state file in the `docs` directory of that application. | O3 | Critical | Test |
| WFST-AR-00011 | The state file shall hold plain text in which a line-based diff shows each changed item on its own lines. | O3 | Value adding | Inspection |
| WFST-AR-00012 | When a write of the state file is interrupted, the state file shall hold either the complete state before the command or the complete state after it. | O3 | Critical | Test |
| WFST-AR-00013 | When the tool refuses a command, the state file shall stay unchanged. | O3 | Critical | Test |
| WFST-AR-00014 | After every accepted command that changes the state, the tool shall regenerate the status report in the `docs` directory of the application. | O3 | Critical | Test |
| WFST-AR-00015 | The status report shall state that the tool generates it and that it is not edited by hand. | O3 | Value adding | Inspection |

### Restart safety

| ID | Requirement | Traces to | Priority | Verification |
| --- | --- | --- | --- | --- |
| WFST-FR-00001 | When a state-changing command arrives with a request ID that the tool already applied, the tool shall leave the state unchanged and return the result of the first run. | O5 | Critical | Test |
| WFST-FR-00002 | The tool shall refuse a state-changing command that has no request ID. | O5 | Critical | Test |

### Task state

| ID | Requirement | Traces to | Priority | Verification |
| --- | --- | --- | --- | --- |
| WFST-FR-00010 | The tool shall store for each task its ID, story, kind, increment, dependencies, definition of done, state, wait reason, changed files with a one-line summary per file, and open findings. | O1 | Critical | Test |
| WFST-FR-00011 | The tool shall accept the task kinds story, rework, defect, and cleanup, and refuse any other kind. | O1 | Critical | Test |
| WFST-FR-00012 | The tool shall accept the task states planned, in progress, verified, waiting, done, and retired, and refuse any other state. | O1 | Critical | Test |
| WFST-FR-00013 | The tool shall accept a task state change only from planned to in progress, from in progress to verified, from verified to done, from verified to in progress, from planned, in progress, or verified to waiting, from waiting to planned, from in progress or verified to planned, and from any state other than done or retired to retired. | O1 | Critical | Test |
| WFST-FR-00014 | The tool shall refuse the change from planned to in progress while any dependency of the task is not done. | O1 | Critical | Test |
| WFST-FR-00015 | The tool shall refuse the change from planned to in progress while no plan approval is recorded. | O1 | Critical | Test |
| WFST-FR-00016 | The tool shall refuse a change to waiting that has no wait reason. | O1 | Critical | Test |
| WFST-FR-00017 | The tool shall refuse a task dependency on an ID that is not a task of the same application. | O1 | Critical | Test |
| WFST-FR-00018 | When a task is retired, the tool shall remove the task from the dependencies of every other task. | O1 | Critical | Test |
| WFST-FR-00019 | The tool shall refuse a new task for a story in the deferred list. | O1 | Value adding | Test |
| WFST-FR-00020 | When a story moves to the deferred list, the tool shall retire every task of the story that is not done. | O1 | Value adding | Test |
| WFST-FR-00021 | The tool shall refer to story acceptance criteria and requirement clauses by stable identifiers, never by their text. | O1 | Critical | Test |

### Story and increment state

| ID | Requirement | Traces to | Priority | Verification |
| --- | --- | --- | --- | --- |
| WFST-FR-00025 | The tool shall store for each story its ID, increment, dependencies on other stories, story acceptance, failed acceptance passes, re-check requirement IDs, waivers, and acceptance test files. | O1 | Critical | Test |
| WFST-FR-00026 | The tool shall derive the story state, ignoring retired tasks, as the first match in this order: retired, deferred, done when every task is done and the story acceptance passed, ready for acceptance when every task is done and the story acceptance is pending, waiting when every task that is not done is waiting, planned when every task is planned, otherwise in progress. | O1 | Critical | Test |
| WFST-FR-00027 | The tool shall treat a story without tasks as having every task done when it derives the story state. | O1 | Critical | Test |
| WFST-FR-00028 | When a story acceptance passes, the tool shall set the failed acceptance passes of the story to zero and clear its re-check requirement IDs. | O1 | Critical | Test |
| WFST-FR-00029 | When a story acceptance fails, the tool shall add one to the failed acceptance passes of the story. | O1 | Critical | Test |
| WFST-FR-00030 | The tool shall derive an increment as done when every story in it is done or retired and every cleanup task of its retired stories is done. | O1 | Critical | Test |

### Next work

| ID | Requirement | Traces to | Priority | Verification |
| --- | --- | --- | --- | --- |
| WFST-FR-00035 | The tool shall answer the next work as the first match in this order: `Ask product owner` when a question is pending, `Ask product owner` with a plan approval question when no plan approval is recorded, `Story acceptance` for the first story in plan order that is ready for acceptance whose story dependencies are done, `Hand off to developer` for the first task in plan order that is planned, in progress, or verified and whose dependencies are done, `Plan waiting` when tasks remain that cannot start, otherwise `Plan complete`. | O1 | Critical | Test |
| WFST-FR-00036 | The `Plan waiting` answer shall name each task that cannot start, with its wait reason or the dependency that blocks it. | O1 | Critical | Test |
| WFST-FR-00037 | When an accepted command makes a story done, the tool shall write the gate line `Story done` with the story ID before the next-step signal. | O1 | Critical | Test |
| WFST-FR-00038 | When an accepted command makes an increment done, the tool shall write the gate line `Increment done` with the increment ID after every `Story done` line. | O1 | Critical | Test |

### Decisions, questions, and findings

| ID | Requirement | Traces to | Priority | Verification |
| --- | --- | --- | --- | --- |
| WFST-FR-00040 | The tool shall record each product owner answer verbatim, with its date, the asking agent, the question, and the item key it settles. | O1 | Critical | Test |
| WFST-FR-00041 | The tool shall answer, for an item key, every recorded product owner answer that settles it. | O1 | Critical | Test |
| WFST-FR-00042 | The tool shall store pending questions with their options and default, and remove a question when its answer is recorded. | O1 | Critical | Test |
| WFST-FR-00043 | The tool shall store security findings recorded for later, with the reporting agent, the task, and the date. | O3 | Value adding | Test |
| WFST-FR-00044 | The tool shall answer, for a finding text and location, whether the same finding is already recorded. | O3 | Value adding | Test |

### Requirement coverage

| ID | Requirement | Traces to | Priority | Verification |
| --- | --- | --- | --- | --- |
| WFST-FR-00050 | The tool shall store for each requirement ID its status: draft, approved, superseded, or retired. | O3 | Critical | Test |
| WFST-FR-00051 | The tool shall refuse a new task that covers a requirement whose status is not approved. | O3 | Critical | Test |
| WFST-FR-00052 | When a requirement becomes superseded, the tool shall store the ID of the requirement that replaces it. | O3 | Critical | Test |
| WFST-FR-00053 | The tool shall derive, for each approved requirement, implemented when every task that covers it is done, and verified when every story that maps to it passed story acceptance. | O3 | Value adding | Test |

### Migration

| ID | Requirement | Traces to | Priority | Verification |
| --- | --- | --- | --- | --- |
| WFST-FR-00060 | The tool shall create the state of an existing plan from structured input that lists its stories, tasks, dependencies, states, wait reasons, and recorded answers. | O3 | Critical | Test |
| WFST-FR-00061 | The tool shall refuse migration input that holds a dependency on an ID that is not in the input. | O3 | Critical | Test |

### Security

| ID | Requirement | Traces to | Priority | Verification |
| --- | --- | --- | --- | --- |
| WFST-AR-00030 | The tool shall read and write files only inside the application directory given in the command. | O1 | Critical | Test |
| WFST-AR-00031 | The tool shall treat every command argument as data and pass no argument to a shell or an interpreter. | O1 | Critical | Inspection, test |
| WFST-AR-00032 | The tool shall open no network connection. | O1 | Critical | Inspection |

### Build and quality

| ID | Requirement | Traces to | Priority | Verification |
| --- | --- | --- | --- | --- |
| WFST-AR-00020 | Each scenario in the scenario table of the state machine draft shall have an automated test that passes. | O2 | Critical | Test run |

The repository-wide requirements GEDT-AR-00032, GEDT-AR-00033, GEDT-AR-00049, and GEDT-AR-00053 apply to the tool.

## Interfaces

| Interface | Direction | Content | Error handling |
| --- | --- | --- | --- |
| Command line | Agent to tool | One command with its arguments, the application directory, and a request ID for state-changing commands | Refused command: non-zero exit status and reason on standard error |
| Standard output | Tool to agent | Gate lines and one next-step signal, or the requested data | None; written only for accepted commands |
| State file | Tool only | Complete workflow state of one application | Unchanged after a refused or interrupted command |
| Status report | Tool to agents and product owner | Human-readable view of the state file | Regenerated after every accepted state change |

## Backwards compatibility

- The existing `gui_editor/docs/PLAN.md` holds plan state in prose and tables.
- WFST-FR-00060 moves that state into the tool from structured input that the planner agent prepares.
- The tool does not read `PLAN.md`; the plan content in it stays with the planner agent.

## Feature interaction

- The orchestrator sends task state changes, records product owner answers, and asks for the next work.
- The planner creates and changes plan items, re-plans, applies decisions, and prepares migration input.
- The architect sets requirement status.
- The developer, tester, and reviewer read their task and the recorded answers that settle an item before they raise it.
- The business-analyst reads the status report.
- The [state machine draft](proposed_statemachine_draft.md) describes each use in its Workflow state tool section.

## Requirements to be tested

- Every requirement in this document with Test or Test run as verification.
- Every scenario in the scenario table of the state machine draft, through WFST-AR-00020.

## Legacy test case updates

- None; the tool has no earlier tests.
