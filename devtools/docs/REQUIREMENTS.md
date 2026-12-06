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
  - The guard hooks that limit the shell commands of the agents that use the tool, and agent edits of the files of the tool.
- Out of scope:
  - Plan content such as MVP scope, increments, and risks.
  - Reading or writing `USER_STORIES.md`, `REQUIREMENTS.md`, or source code.
  - Running agents and talking to the product owner.
  - Git operations.

### Vocabulary

- Accepted command: A command the tool applies or answers.
- Agent definition: The prompt file of an agent in `.claude/agents/`.
- Agent workflow: The chain of agents routed by the orchestrator agent, described in the [state machine draft](proposed_statemachine_draft.md).
- Application: A sub-application of the repository with its own `docs` directory.
- Approval marker: A flag that the caller sends with a product owner answer to record that the answer approves the plan.
- Bring back: Move a story from the deferred list into an increment of the plan.
- Caller: The agent that sends a state-changing command, named by the `--by` flag; part of the normalized command.
- Counted task: A task that covers a requirement, is not retired, and belongs to a story that is not retired; only counted tasks count toward requirement coverage.
- Gate line: An output line, `Story done` or `Increment done`, that the orchestrator turns into a product owner gate.
- Host user: The user of the host system who starts a tool image run.
- Increment: A label that stories and tasks name; the tool stores no increment item, so an increment exists while a story names it.
- Item key: The stable identifier of the item a product owner answer settles, for example a task ID, a story ID, or a requirement ID; WFST-FR-00200 keeps these IDs unique across the three kinds, so an item key names one item.
- Next-step signal: One of the signals the planner emits in the agent workflow, for example `Hand off to developer`.
- Normalized command: The command words of a command, then each of its flags in the order given with its value, without the `--app` flag and its value; the `--request` flag and its value stay in.
- Plan order: The order of increments, stories, and tasks that WFST-FR-00114 to WFST-FR-00116 define.
- Plan revision: The number of applied requests in the request log; each accepted state change raises the plan revision by one.
- Question ID: The identifier of a pending question, which the answer that settles the question names.
- Refused command: A command the tool does not apply, because the state machine does not allow it or its input is invalid.
- Request ID: An identifier that the caller sends with a state-changing command, so that a repeated command is recognized.
- Result line: The output line that states the outcome of the command itself, for example the finding line of `finding record` or the `Imported:` line of `import`; WFST-AR-00161 names the commands that write one.
- Security finding: A security issue outside the scope of a task that an agent records for later under a `Finding-` ID; not one of the open findings of a task in WFST-FR-00009.
- SRS: Software Requirements Specification.
- State file: The file that holds the workflow state of one application.
- Status report: The generated, human-readable view of the state file.
- STS: Software Testing Specification.
- Tool image run: A command started in the tool image of GEDT-AR-00034, in which the build checks of the tool run under WFST-AR-00100.

### References

- [01_initial_charter.md](01_initial_charter.md): objectives O1 to O5.
- [USER_STORIES.md](USER_STORIES.md): stories WFST-STORY-00001 to WFST-STORY-00009.
- [proposed_statemachine_draft.md](proposed_statemachine_draft.md): state machine design, transition tables, and scenarios.

### Overview

- **[Traceability matrix](#traceability-matrix):** charter objectives and user stories, and the requirements that serve them.
- **[Architecture and interface overview](#architecture-and-interface-overview):** the tool between the agents and the files.
- **[Requirements](#requirements):** requirements grouped by subject.
- **[Interfaces](#interfaces):** command line, state file, and status report.
- **[Backwards compatibility](#backwards-compatibility):** existing plans.
- **[Feature interaction](#feature-interaction):** how agents use the tool.
- **[Requirements to be tested](#requirements-to-be-tested):** test obligations.

## Traceability matrix

| Objective | Requirements |
| --- | --- |
| O1 State machine rules enforced by code | WFST-AR-00031 to WFST-AR-00034, WFST-AR-00037, WFST-AR-00039, WFST-AR-00046, WFST-AR-00071, WFST-AR-00073, WFST-AR-00089 to WFST-AR-00092, WFST-AR-00094, WFST-AR-00097, WFST-AR-00098, WFST-AR-00119 to WFST-AR-00122, WFST-AR-00124 to WFST-AR-00126, WFST-AR-00128 to WFST-AR-00133, WFST-AR-00135, WFST-AR-00137, WFST-AR-00211, WFST-AR-00212, WFST-TR-00140 to WFST-TR-00142, WFST-AR-00146 to WFST-AR-00150, WFST-AR-00178 to WFST-AR-00182, WFST-AR-00167, WFST-FR-00009, WFST-FR-00011 to WFST-FR-00029, WFST-FR-00031 to WFST-FR-00034, WFST-FR-00041, WFST-FR-00070 to WFST-FR-00074, WFST-FR-00077 to WFST-FR-00096, WFST-FR-00100 to WFST-FR-00110, WFST-FR-00114 to WFST-FR-00117, WFST-FR-00120 to WFST-FR-00129, WFST-FR-00131, WFST-FR-00135 to WFST-FR-00152, WFST-FR-00191 to WFST-FR-00193, WFST-FR-00199 to WFST-FR-00201, WFST-FR-00204 to WFST-FR-00206 |
| O2 Scenarios proven by automated tests | WFST-TR-00081, WFST-AR-00102, WFST-TR-00143, WFST-TR-00144, WFST-TR-00153 to WFST-TR-00156, WFST-AR-00176, WFST-TR-00177 |
| O3 State that survives a restart or a new session | WFST-AR-00010 to WFST-AR-00019, WFST-AR-00021 to WFST-AR-00023, WFST-AR-00025 to WFST-AR-00029, WFST-AR-00038, WFST-AR-00040 to WFST-AR-00045, WFST-AR-00047 to WFST-AR-00049, WFST-AR-00067 to WFST-AR-00070, WFST-AR-00085 to WFST-AR-00088, WFST-AR-00095, WFST-AR-00096, WFST-FR-00045 to WFST-FR-00047, WFST-FR-00050 to WFST-FR-00052, WFST-FR-00054 to WFST-FR-00057, WFST-FR-00061, WFST-AR-00139, WFST-AR-00151, WFST-AR-00152, WFST-AR-00157, WFST-AR-00158, WFST-FR-00160 to WFST-FR-00178, WFST-FR-00180 to WFST-FR-00190, WFST-FR-00194, WFST-FR-00202, WFST-FR-00203, WFST-FR-00207, WFST-FR-00208 |
| O4 Agent runs spent only on recording a task state change | WFST-AR-00001, WFST-AR-00004, WFST-AR-00006, WFST-AR-00008, WFST-AR-00050, WFST-AR-00052 to WFST-AR-00058, WFST-AR-00061, WFST-AR-00062, WFST-AR-00064, WFST-AR-00065, WFST-AR-00074 to WFST-AR-00080, WFST-AR-00093, WFST-AR-00116 to WFST-AR-00118, WFST-AR-00159 to WFST-AR-00161, WFST-AR-00175, WFST-AR-00184, WFST-AR-00209, WFST-AR-00210, WFST-FR-00130, WFST-FR-00132 to WFST-FR-00134 |
| O5 Defects in workflow state handling found by an audit | WFST-TR-00081, WFST-AR-00100, WFST-AR-00101, WFST-AR-00103, WFST-AR-00104, WFST-AR-00110, WFST-AR-00187, WFST-TR-00213, WFST-FR-00002 to WFST-FR-00007, WFST-FR-00195 to WFST-FR-00198 |

The story table gives the stories of each requirement; the Traces to column of each requirement table names the objective, and also the stories of the requirements derived from the stories, WFST-AR-00139, WFST-TR-00140 to WFST-TR-00144, WFST-AR-00146 to WFST-AR-00152, WFST-AR-00157 to WFST-AR-00161, WFST-AR-00175, WFST-AR-00176, WFST-TR-00177, WFST-AR-00178 to WFST-AR-00182, WFST-AR-00184, WFST-AR-00209, WFST-AR-00211, WFST-AR-00212, and WFST-FR-00202 to WFST-FR-00206.

| Story | Requirements |
| --- | --- |
| WFST-STORY-00001 State file | WFST-AR-00010 to WFST-AR-00013, WFST-AR-00016 to WFST-AR-00019, WFST-AR-00021 to WFST-AR-00023, WFST-AR-00026 to WFST-AR-00029, WFST-AR-00039 to WFST-AR-00046, WFST-AR-00048, WFST-AR-00049, WFST-AR-00067 to WFST-AR-00070, WFST-AR-00088 to WFST-AR-00090, WFST-AR-00095 to WFST-AR-00097, WFST-FR-00009, WFST-FR-00021, WFST-FR-00077, WFST-FR-00078, WFST-FR-00200 to WFST-FR-00202, WFST-FR-00204 |
| WFST-STORY-00002 Task transitions | WFST-AR-00001, WFST-AR-00004, WFST-AR-00006, WFST-AR-00008, WFST-AR-00031, WFST-AR-00033, WFST-AR-00034, WFST-AR-00049, WFST-AR-00050, WFST-AR-00054 to WFST-AR-00058, WFST-AR-00061, WFST-AR-00071, WFST-AR-00073, WFST-AR-00074, WFST-AR-00093, WFST-AR-00094, WFST-AR-00098, WFST-AR-00116 to WFST-AR-00118, WFST-AR-00125, WFST-AR-00159, WFST-AR-00210, WFST-FR-00002 to WFST-FR-00007, WFST-FR-00009, WFST-FR-00011 to WFST-FR-00019, WFST-FR-00022 to WFST-FR-00024, WFST-FR-00070 to WFST-FR-00072, WFST-FR-00117, WFST-FR-00135 to WFST-FR-00138, WFST-FR-00141 to WFST-FR-00152, WFST-FR-00195 to WFST-FR-00198, WFST-FR-00205, WFST-FR-00206 |
| WFST-STORY-00003 Derived state | WFST-AR-00055, WFST-AR-00093, WFST-AR-00139, WFST-AR-00157, WFST-AR-00158, WFST-FR-00020, WFST-FR-00025 to WFST-FR-00029, WFST-FR-00031 to WFST-FR-00034, WFST-FR-00045 to WFST-FR-00047, WFST-FR-00050 to WFST-FR-00052, WFST-FR-00054 to WFST-FR-00057, WFST-FR-00073, WFST-FR-00074, WFST-FR-00079 to WFST-FR-00096, WFST-FR-00204 |
| WFST-STORY-00004 Next work | WFST-AR-00062, WFST-AR-00064, WFST-AR-00065, WFST-AR-00076 to WFST-AR-00080, WFST-AR-00159 to WFST-AR-00161, WFST-FR-00100 to WFST-FR-00110, WFST-FR-00114 to WFST-FR-00116, WFST-FR-00132, WFST-FR-00133, WFST-FR-00191 to WFST-FR-00193, WFST-FR-00199 |
| WFST-STORY-00005 Questions and answers | WFST-AR-00037, WFST-FR-00041, WFST-FR-00120 to WFST-FR-00129, WFST-FR-00131, WFST-FR-00134, WFST-FR-00139, WFST-FR-00140, WFST-FR-00203 |
| WFST-STORY-00006 Status report | WFST-AR-00014, WFST-AR-00015, WFST-AR-00025, WFST-AR-00038, WFST-AR-00047, WFST-AR-00052, WFST-AR-00053, WFST-AR-00085, WFST-AR-00086, WFST-AR-00139, WFST-AR-00157, WFST-AR-00158, WFST-AR-00184, WFST-AR-00209, WFST-FR-00007, WFST-FR-00130 |
| WFST-STORY-00007 Verification | WFST-TR-00081, WFST-AR-00102, WFST-AR-00103, WFST-TR-00140 to WFST-TR-00144, WFST-AR-00176, WFST-TR-00177 |
| WFST-STORY-00008 Agent definitions | WFST-AR-00119 to WFST-AR-00122, WFST-AR-00124 to WFST-AR-00126, WFST-AR-00128 to WFST-AR-00133, WFST-AR-00135, WFST-AR-00137, WFST-AR-00146 to WFST-AR-00150, WFST-AR-00175, WFST-AR-00178 to WFST-AR-00182, WFST-AR-00211, WFST-AR-00212, WFST-TR-00213 |
| WFST-STORY-00009 Migration | WFST-AR-00091, WFST-AR-00092, WFST-AR-00151, WFST-AR-00152, WFST-FR-00061, WFST-FR-00180 to WFST-FR-00190, WFST-FR-00194 |

Secondary requirements, with no story; each rests on a recorded product owner decision or on the mandatory security rules:

- Security findings, product owner decisions of 2026-11-30 and 2026-12-01, and the product owner answer of 2026-12-03 to Change-request-21: WFST-AR-00087, WFST-FR-00160 to WFST-FR-00178, WFST-FR-00207, WFST-FR-00208.
- Supply chain and build hygiene, product owner decisions of 2026-12-02: WFST-AR-00100, WFST-AR-00101, WFST-AR-00104.
- Version rule, product owner decision of 2026-12-02: WFST-AR-00110, WFST-AR-00187.
- No network connection, mandatory security: WFST-AR-00032.
- No caller input that makes a write fail, mandatory security, from the product owner answer of 2026-12-03 to Change-request-23: WFST-AR-00167.
- Test directory isolation, product owner answer of 2026-12-03 on the Task-3 security finding in `devtools/tests/cli_support/mod.rs, fn App::bare`: WFST-TR-00153 to WFST-TR-00156.
- Version command, product owner request of 2026-11-30: WFST-AR-00075.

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
Every requirement traces to a charter objective, and to the stories that the [story table](#traceability-matrix) gives.

### Command interface

| ID | Requirement | Traces to | Priority | Verification |
| --- | --- | --- | --- | --- |
| WFST-AR-00001 | The tool shall run as a command-line program that takes one command and its arguments per invocation. | O4 | Critical | Test |
| WFST-AR-00004 | When the tool refuses a command, the tool shall write the reason to standard error. | O4 | Critical | Test |
| WFST-AR-00006 | The tool shall exit with status 0 after an accepted command whose writes all succeed. | O4; replaces WFST-AR-00003 | Critical | Test |
| WFST-AR-00008 | The tool shall exit with status 4 after a refused command. | O4; replaces WFST-AR-00003 | Critical | Test |
| WFST-AR-00210 | The tool shall exit with status 5 after a system error that stops a command before the tool saves the state file. | O4; replaces WFST-AR-00009 | Critical | Inspection |
| WFST-AR-00050 | When the tool exits with status 4 or 5, the first line of standard error shall hold an HTTP status code, its reason phrase, a colon, and the reason, for example `409 Conflict: ...`. | O4 | Critical | Inspection |
| WFST-AR-00052 | When the tool exits with status 2, the first line of standard error shall start with `202 Accepted:` and name the write that failed. | O4 | Critical | Inspection |
| WFST-AR-00053 | When the tool exits with status 2, the tool shall write the same standard output as after the same command with all writes successful. | O4 | Critical | Inspection |
| WFST-AR-00054 | The tool shall take every value of a command as the value of a named flag, and take each item of a list from a separate occurrence of the flag of that list. | O4 | Critical | Test |
| WFST-AR-00055 | The tool shall refuse an unknown command, an unknown subcommand, and an argument that is neither a flag nor the value of the flag before it. | O4 | Critical | Test |
| WFST-AR-00056 | The tool shall refuse a flag that the command does not know. | O4 | Critical | Test |
| WFST-AR-00057 | The tool shall refuse a command without one of its required flags. | O4 | Critical | Test |
| WFST-AR-00058 | The tool shall refuse a single-value flag given more than once. | O4 | Critical | Test |
| WFST-AR-00061 | The tool shall refuse a request ID on a command that does not change the state. | O4 | Value adding | Test |
| WFST-AR-00062 | The tool shall write each output item on its own line, in the form `key: value`, other than the bare signal lines `Plan waiting` and `Plan complete`, the Markdown status report that the `report` command writes under WFST-FR-00130, and the plain text that the `help` command writes under WFST-AR-00076 and WFST-AR-00077. | O4 | Critical | Test |
| WFST-AR-00064 | Under `Ask product owner`, the tool shall write one line per pending question. | O4 | Critical | Test |
| WFST-AR-00065 | The tool shall escape each backslash and each line feed of free text in standard output as the state file escapes them. | O4 | Critical | Test |
| WFST-AR-00074 | The tool shall take the application directory as an argument of every command other than `version` and `help`. | O4; replaces WFST-AR-00002 | Critical | Test |
| WFST-AR-00075 | The `version` command, and the `--version` flag given alone, shall write `Version: ` followed by the version of the tool. | O4 | Value adding | Test |
| WFST-AR-00076 | The `help` command, and the `--help` or `-h` flag given alone, shall write the usage line, then every command with its flags, grouped into commands that do not change the state and commands that change the state, then the exit statuses. | O4 | Value adding | Test |
| WFST-AR-00077 | The `help` command followed by the words of a command shall write the usage of that command only. | O4 | Value adding | Test |
| WFST-AR-00078 | The tool shall refuse the `help` command followed by words that name no command, with the status `404 Not Found`. | O4 | Value adding | Test |
| WFST-AR-00079 | The tool shall refuse a flag on the `version` command and on the `help` command, with the status `400 Bad Request`. | O4 | Value adding | Test |
| WFST-AR-00080 | The help text shall list exactly the commands and flags that the tool accepts. | O4 | Value adding | Test |
| WFST-AR-00093 | The tool shall offer the commands that change the state: `story add`, `story defer`, `story retire`, `story bring-back`, `story reopen`, `task add`, `task update`, `task state`, `acceptance record`, `question add`, `answer record`, `req status`, `finding record`, `finding close`, `finding reopen`, and `import`. | O4; replaces WFST-AR-00084 | Critical | Test |
| WFST-AR-00116 | The tool shall offer the commands that do not change the state: `next`, `report`, `revision`, `task show`, `story show`, `answer find`, `question list`, `finding find`, and `finding list`. | O4; replaces WFST-AR-00083 | Critical | Test |
| WFST-AR-00117 | The tool shall choose the status code of WFST-AR-00050 by the kind of refusal: 400 Bad Request for invalid arguments, 403 Forbidden for a symbolic link, a file that is not a regular file, a `docs` directory replaced during the command, or a caller that may not change the state, 404 Not Found for a named item or path that does not exist, 409 Conflict for a rule of the state machine or a request ID clash, 422 Unprocessable Content for a broken state file, and 500 Internal Server Error for a system error. | O4; replaces WFST-AR-00051 | Critical | Test |
| WFST-AR-00118 | When a command breaks more than one rule, the tool shall refuse it for the first broken rule in this order: the argument shape with `400 Bad Request`, which covers argument parsing, an unknown command, a request ID on a command that does not change the state or none on a command that does, an unknown, repeated, or missing flag, a flag without a value, an empty application directory value, an empty or blank caller, a malformed request ID, and an argument that the request log cannot hold; then the caller with `403 Forbidden`; then the application path and its files with `403 Forbidden` or `404 Not Found`; then the state file with `422 Unprocessable Content`; then the request log with `409 Conflict` for a request ID clash; then the values with `400 Bad Request`; then the named items and the rules of the state machine with `404 Not Found` or `409 Conflict`, in the order each command checks them. | O4 | Critical | Test |
| WFST-AR-00159 | The tool shall write the result of every accepted command to standard output, as zero or one result line, then zero or more gate lines, then one next-step signal or the requested data. | WFST-STORY-00002, WFST-STORY-00004; O4; replaces WFST-AR-00005 | Critical | Test |
| WFST-AR-00160 | After an accepted command that changes the state, the tool shall write the result line of the command, when the command has one, then the gate lines, then the next work answer. | WFST-STORY-00004; O4; replaces WFST-AR-00063 | Critical | Test |
| WFST-AR-00161 | The tool shall write a result line only after the commands `finding record`, `finding close`, `finding reopen`, and `import`. | WFST-STORY-00004; O4 | Value adding | Test |
| WFST-AR-00184 | The tool shall exit with status 2 after an accepted command whose state file the tool saved and whose directory sync failed. | WFST-STORY-00006; O4; replaces WFST-AR-00162 | Critical | Inspection |
| WFST-AR-00209 | The tool shall exit with status 2 after an accepted command whose state file the tool saved and whose status report write failed. | WFST-STORY-00006; O4; replaces WFST-AR-00185 | Critical | Inspection |

### Persistence

| ID | Requirement | Traces to | Priority | Verification |
| --- | --- | --- | --- | --- |
| WFST-AR-00010 | The tool shall keep the complete workflow state of an application in one state file in the `docs` directory of that application. | O3 | Critical | Test |
| WFST-AR-00011 | The state file shall hold plain text in which a line-based diff shows each changed item on its own lines. | O3 | Value adding | Inspection |
| WFST-AR-00012 | When a write of the state file is interrupted, the state file shall hold either the complete state before the command or the complete state after it. | O3 | Critical | Test |
| WFST-AR-00013 | When the tool refuses a command, the state file shall stay unchanged. | O3 | Critical | Test |
| WFST-AR-00014 | After every accepted command that changes the state, the tool shall regenerate the status report in the `docs` directory of the application. | O3 | Critical | Test |
| WFST-AR-00015 | The status report shall state that the tool generates it and that it is not edited by hand. | O3 | Value adding | Inspection |
| WFST-AR-00016 | When the state file of an application does not exist, the tool shall treat the workflow state of the application as an empty plan. | O3 | Critical | Test |
| WFST-AR-00017 | The tool shall create the state file with the first accepted command that changes the state of an empty plan. | O3 | Critical | Test |
| WFST-AR-00018 | When the state file of an application does not exist, the tool shall answer a command that does not change the state without creating the state file. | O3 | Value adding | Test |
| WFST-AR-00019 | The tool shall refuse every command when the state file holds an unknown format version, an unknown record type, an unknown field, a record without one of its required fields, a record out of the fixed record type order, a field without `=`, a field given twice in one record, an unknown escape sequence, a last line without a final line feed, or a task whose changed-files list and changed-summaries list differ in length. | O3 | Critical | Test |
| WFST-AR-00021 | The tool shall refuse every command when the state file holds an identifier that WFST-AR-00033 refuses or a text that WFST-AR-00034 refuses. | O3 | Critical | Test |
| WFST-AR-00022 | The tool shall refuse every command when the state file holds a task dependency on a task that does not exist, a story dependency on a story that does not exist, a task of a story that does not exist, an ID used twice, a wait reason of a task that is not waiting, a waiting task without a wait reason, a replacement ID of a requirement that is not superseded, or a superseded requirement without a replacement ID. | O3 | Critical | Test |
| WFST-AR-00023 | When the tool refuses a command because of the state file, the refusal message shall name the line number of the state file and the problem found on that line. | O3 | Critical | Test |
| WFST-AR-00025 | The status report shall list increments, stories, and tasks in plan order, pending questions and product owner answers in the order the tool recorded them, and requirements in ID order. | O3 | Value adding | Test |
| WFST-AR-00026 | When two commands that change the state run on the same application at the same time, the tool shall run the second command after the first command ends. | O3 | Critical | Test |
| WFST-AR-00027 | When a process of the tool ends before its command finishes, the tool shall run the next command on the same application without waiting for the ended process. | O3 | Critical | Test |
| WFST-AR-00028 | The state file shall hold stories, tasks, pending questions, and product owner answers in the order the tool recorded them. | O3 | Critical | Test |
| WFST-AR-00029 | The state file shall hold every increment that a story has named, in the order the increments were first named. | O3 | Critical | Test |
| WFST-AR-00038 | The status report shall show each product owner answer on one line, with each line feed and each backslash of the answer text escaped as the state file escapes them, so that line-based tools process the report. | O3 | Value adding | Test |
| WFST-AR-00040 | When the tool loads a valid state file and writes the loaded state without a change, the written file shall be byte-identical to the loaded file. | O3 | Critical | Test |
| WFST-AR-00041 | The tool shall refuse every command when the state file holds an increment named in two increment records, a story or task that names an increment without an increment record, an active story without an increment, a deferred story with an increment, a story or task dependency on itself, a dependency on a retired story or task, the same ID twice in one dependency, covered requirement, definition of done, or re-check list, a covered or re-check ID that is not a requirement, a replacement ID equal to the ID of its own requirement, a story, task, or requirement with the ID `plan`, a question ID used by two pending questions, by two answers, or by a pending question and an answer, or an answer with the approval marker whose item key is not `plan`. | O3 | Critical | Test |
| WFST-AR-00042 | When the `docs` directory of the application does not exist, the tool shall refuse every command with a refusal message that names the missing path. | O3 | Critical | Test |
| WFST-AR-00043 | When the tool refuses a command because the `docs` directory does not exist, the tool shall create no file and no directory. | O3 | Critical | Test |
| WFST-AR-00044 | The tool shall refuse every command when a line of the state file differs from the line that the tool writes for the loaded state, so that WFST-AR-00040 holds for every state file the tool accepts. | O3 | Critical | Test |
| WFST-AR-00045 | When the tool refuses a state file under WFST-AR-00044, the refusal message shall name the first line that differs. | O3 | Critical | Test |
| WFST-AR-00047 | In the question texts, options, defaults, wait reasons, and the answer date, asking agent, question, and answer text that the status report shows, the tool shall first escape each backslash and line feed as WFST-AR-00038 does, then write `<` as `&lt;`, `>` as `&gt;`, `&` as `&amp;`, and each `[`, `]`, and backtick with a backslash before it, so that a Markdown viewer shows the text as typed. | O3 | Critical | Test |
| WFST-AR-00048 | The tool shall refuse every command when the state file holds a cycle of task dependencies or a cycle of story dependencies. | O3 | Critical | Test |
| WFST-AR-00049 | The state file shall hold each applied request ID with its normalized command and the standard output of its first run. | O3 | Critical | Test |
| WFST-AR-00067 | The tool shall refuse every command when the state file holds the same request ID twice. | O3 | Critical | Test |
| WFST-AR-00068 | The tool shall refuse every command when the state file or the status report exists and is not a regular file. | O3 | Critical | Test |
| WFST-AR-00069 | The tool shall refuse every command when the state file is not valid UTF-8, with a refusal message that names the first line that is not valid UTF-8. | O3 | Critical | Test |
| WFST-AR-00070 | The tool shall refuse a state-changing command when the `docs` path of the application no longer names the directory that the command locked. | O3 | Critical | Test |
| WFST-AR-00085 | The status report shall hold, in this order: the line of WFST-AR-00015, the next work answer, the pending questions, the increments with their done state, the stories with their story state, the tasks with their state, wait reason, dependencies, and open review findings, the coverage of each approved requirement, every product owner answer, and every security finding in the order the tool recorded the findings. | O3; replaces WFST-AR-00024 | Value adding | Test |
| WFST-AR-00086 | In the reporting agent, location, finding text, close reason, and reopen reason of each security finding, and in each open review finding of a task, that the status report shows, the tool shall escape the text as WFST-AR-00047 escapes the answer text. | O3 | Critical | Test |
| WFST-AR-00087 | The state file shall hold security findings in the order the tool recorded them. | O3 | Critical | Test |
| WFST-AR-00088 | The tool shall refuse every command when the state file holds a finding ID that is not `Finding-` followed by a number without a sign or a leading zero, a finding whose number differs from its position in the recording order, counted from 1, two findings with the same finding ID, a finding whose item is not a task or a story of the plan, a closed finding without a close reason, an open finding with a close reason, a closed finding with a reopen reason, or two findings with the same location and the same finding text. | O3 | Critical | Test |
| WFST-AR-00095 | The tool shall refuse every command when the state file is larger than 10,485,760 bytes, before it reads the file, with a refusal message that names the file and the limit. | O3 | Critical | Test |
| WFST-AR-00096 | The tool shall refuse every command when the state file holds a date that is not a valid calendar date written as `YYYY-MM-DD`. | O3 | Critical | Test |
| WFST-AR-00139 | In the coverage of each approved requirement, the status report shall list every task that covers the requirement, with its task state. | WFST-STORY-00003, WFST-STORY-00006; O3 | Critical | Test |
| WFST-AR-00157 | The status report shall show the coverage of each approved requirement, with the covering tasks of WFST-AR-00139, on one line, so that line-based tools process the report. | WFST-STORY-00003, WFST-STORY-00006; O3 | Critical | Test |
| WFST-AR-00158 | In the coverage of each approved requirement, the status report shall list the covering tasks of WFST-AR-00139 in plan order. | WFST-STORY-00003, WFST-STORY-00006; O3 | Critical | Test |

### Restart safety

| ID | Requirement | Traces to | Priority | Verification |
| --- | --- | --- | --- | --- |
| WFST-FR-00002 | The tool shall refuse a state-changing command that has no request ID. | O5 | Critical | Test |
| WFST-FR-00003 | When a state-changing command arrives with a request ID that the tool already applied to the same normalized command, the tool shall leave the state unchanged and write the standard output of the first run. | O5; replaces WFST-FR-00001 | Critical | Test |
| WFST-FR-00004 | The tool shall refuse a state-changing command whose request ID the tool already applied to a different normalized command. | O5; replaces WFST-FR-00001 | Critical | Test |
| WFST-FR-00005 | When the tool refuses a command, the tool shall store nothing of its request ID. | O5 | Critical | Test |
| WFST-FR-00006 | The tool shall refuse a request ID that WFST-AR-00033 refuses for an identifier. | O5 | Critical | Test |
| WFST-FR-00007 | When the tool answers a repeated request under WFST-FR-00003, the tool shall regenerate the status report. | O5 | Value adding | Test |
| WFST-FR-00195 | The tool shall derive the plan revision as the number of request records in the request log. | O5 | Critical | Test |
| WFST-FR-00196 | The `revision` command shall write `Revision: ` followed by the plan revision. | O5 | Critical | Test |
| WFST-FR-00197 | The tool shall refuse a state-changing command that names no caller, or whose caller value is empty or holds only whitespace, with the status `400 Bad Request`. | O5 | Critical | Test |
| WFST-FR-00198 | The tool shall refuse a state-changing command whose caller is not `orchestrator`, `planner`, or `architect`, with the status `403 Forbidden`. | O5 | Critical | Test |

### Command output

| ID | Requirement | Traces to | Priority | Verification |
| --- | --- | --- | --- | --- |
| WFST-FR-00130 | The `report` command shall write the status report to standard output without writing any file. | O4 | Value adding | Test |
| WFST-FR-00131 | When the tool records a product owner answer, the tool shall stamp the answer with the current calendar date in UTC, written as `YYYY-MM-DD`. | O1 | Critical | Test |
| WFST-FR-00132 | The `task show` command shall write every field of WFST-FR-00009 of the named task. | O4 | Critical | Test |
| WFST-FR-00133 | The `story show` command shall write every field of WFST-FR-00025 of the named story and its story state. | O4 | Critical | Test |
| WFST-FR-00134 | The `question list` command shall write each pending question on one line, with its question ID, item key, question text, options, and default. | O4 | Value adding | Test |

### Task state

| ID | Requirement | Traces to | Priority | Verification |
| --- | --- | --- | --- | --- |
| WFST-FR-00009 | The tool shall store for each task its ID, story, kind, increment, dependencies, covered requirements, definition of done, state, wait reason, changed files with a one-line summary per file, and open findings. | O1; replaces WFST-FR-00010 | Critical | Test |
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
| WFST-FR-00022 | The tool shall refuse a new task dependency on a task whose state is retired. | O1 | Critical | Test |
| WFST-FR-00023 | The tool shall refuse a wait reason in a task state change whose target state is not waiting. | O1 | Critical | Test |
| WFST-FR-00024 | The tool shall refuse a new task for a story whose state is retired. | O1 | Value adding | Test |
| WFST-FR-00135 | The tool shall refuse a task state change whose number of changed files differs from its number of summaries. | O1 | Critical | Test |
| WFST-FR-00136 | For each changed file and the summary at the same position in a task state change, the tool shall set that summary for that path in the changed files of the task, adding the path when the task does not list it. | O1 | Critical | Test |
| WFST-FR-00137 | When a task state change gives open findings, the tool shall replace the open findings of the task with the given findings. | O1 | Critical | Test |
| WFST-FR-00138 | The tool shall refuse a task state change that gives the same changed file path more than once. | O1 | Value adding | Test |
| WFST-FR-00141 | When a task state change asks to clear the open findings, the tool shall empty the open findings of the task. | O1 | Value adding | Test |
| WFST-FR-00142 | The tool shall refuse a task state change that both gives open findings and asks to clear the open findings. | O1 | Value adding | Test |
| WFST-FR-00143 | When a task update gives a list of dependencies, definition of done criteria, or covered requirements, the tool shall replace the stored list of the task with the given list. | O1 | Critical | Test |
| WFST-FR-00144 | When a task update neither gives a list nor asks to clear it, the tool shall keep the stored list of the task. | O1 | Critical | Test |
| WFST-FR-00145 | When a task update asks to clear the dependencies, the definition of done, or the covered requirements, the tool shall empty that list of the task. | O1 | Critical | Test |
| WFST-FR-00146 | The tool shall refuse a task update that both gives a list and asks to clear the same list. | O1 | Value adding | Test |
| WFST-FR-00147 | The tool shall refuse a task update that gives no list, asks to clear no list, gives no changed file, gives no open finding, and does not ask to clear the open findings. | O1 | Value adding | Test |
| WFST-FR-00148 | The tool shall refuse a task update of a task whose state is done or retired. | O1 | Critical | Test |
| WFST-FR-00149 | The tool shall refuse a task update whose lists break a rule that WFST-FR-00017, WFST-FR-00022, WFST-FR-00051, WFST-FR-00054, WFST-FR-00070, WFST-FR-00071, or WFST-FR-00072 states for a new task. | O1 | Critical | Test |
| WFST-FR-00150 | The tool shall refuse a task update whose dependencies would make a cycle of task dependencies, including a dependency of the task on itself. | O1 | Critical | Test |
| WFST-FR-00151 | The tool shall leave the task state unchanged on a task update. | O1 | Critical | Test |
| WFST-FR-00152 | The tool shall apply WFST-FR-00135 to WFST-FR-00138, WFST-FR-00141, and WFST-FR-00142 to the changed files, summaries, and open findings of a task update as it applies them to a task state change. | O1 | Critical | Test |
| WFST-FR-00205 | When the tool refuses a task state change under WFST-FR-00013, the refusal message shall name the task, its current state, and the requested state. | WFST-STORY-00002; O1 | Critical | Test |
| WFST-FR-00206 | The tool shall leave the state of every task other than the named task unchanged on a task state change. | WFST-STORY-00002; O1 | Critical | Test |

### Story and increment state

| ID | Requirement | Traces to | Priority | Verification |
| --- | --- | --- | --- | --- |
| WFST-FR-00025 | The tool shall store for each story its ID, increment, dependencies on other stories, story acceptance, failed acceptance passes, re-check requirement IDs, waivers, and acceptance test files. | O1 | Critical | Test |
| WFST-FR-00026 | The tool shall derive the story state, ignoring retired tasks, as the first match in this order: retired, deferred, done when every task is done and the story acceptance passed, ready for acceptance when every task is done and the story acceptance is pending, waiting when every task that is not done is waiting, planned when every task is planned, otherwise in progress. | O1 | Critical | Test |
| WFST-FR-00027 | The tool shall treat a story without tasks as having every task done when it derives the story state. | O1 | Critical | Test |
| WFST-FR-00028 | When a story acceptance passes, the tool shall set the failed acceptance passes of the story to zero and clear its re-check requirement IDs. | O1 | Critical | Test |
| WFST-FR-00029 | When a story acceptance fails, the tool shall add one to the failed acceptance passes of the story. | O1 | Critical | Test |
| WFST-FR-00031 | The tool shall refuse to move a story to the deferred list when the story state is deferred or retired. | O1 | Value adding | Test |
| WFST-FR-00032 | The tool shall derive an increment as done when every story in it is done or retired. | O1; replaces WFST-FR-00030 | Critical | Test |
| WFST-FR-00033 | When a story in any state other than retired is retired, the tool shall record the story as retired. | O1 | Critical | Test |
| WFST-FR-00034 | When a story is retired, the tool shall retire every task of the story that is not done. | O1 | Critical | Test |
| WFST-FR-00080 | The tool shall refuse to retire a story whose state is retired. | O1 | Critical | Test |
| WFST-FR-00081 | When a task is added to a story, the tool shall set the story acceptance of the story to pending. | O1 | Critical | Test |
| WFST-FR-00082 | The planner has the ability to set the story acceptance of a story back to pending. | O1 | Critical | Test |
| WFST-FR-00083 | When the planner sets the story acceptance of a story back to pending, the tool shall replace the stored re-check requirement IDs of the story with the IDs that the planner names. | O1 | Critical | Test |
| WFST-FR-00084 | The tool shall refuse a story acceptance result, passed or failed, for a story whose state is not ready for acceptance. | O1 | Critical | Test |
| WFST-FR-00085 | When a story moves to the deferred list, the tool shall clear the increment of the story. | O1 | Value adding | Test |
| WFST-FR-00086 | The tool shall refuse to bring back a story when the command names no increment. | O1 | Value adding | Test |
| WFST-FR-00087 | When a story is brought back, the tool shall set the increment of the story to the increment that the command names. | O1 | Value adding | Test |
| WFST-FR-00088 | When a story is brought back, the tool shall set the story acceptance of the story to pending. | O1 | Value adding | Test |
| WFST-FR-00089 | The tool shall refuse a re-check requirement ID that is not a requirement of the same application. | O1 | Critical | Test |
| WFST-FR-00090 | The tool shall refuse to set the story acceptance of a story back to pending when the story state is deferred or retired. | O1 | Critical | Test |
| WFST-FR-00091 | The tool shall refuse to bring back a story that is not deferred. | O1 | Value adding | Test |
| WFST-FR-00092 | When a story acceptance result is recorded, the tool shall add to the acceptance test files of the story each test file of the pass that the story does not list yet. | O1 | Value adding | Test |
| WFST-FR-00093 | When a story acceptance fails, the tool shall keep the story acceptance of the story pending. | O1 | Critical | Test |
| WFST-FR-00094 | When a story acceptance passes, the tool shall set the story acceptance of the story to passed. | O1 | Critical | Test |
| WFST-FR-00095 | When a story is retired, the tool shall remove the story from the story dependencies of every other story. | O1 | Critical | Test |
| WFST-FR-00096 | The tool shall treat a story dependency on a deferred story as a story dependency that is not done. | O1 | Critical | Test |
| WFST-FR-00199 | When the tool records a product owner answer without a question ID whose item key is a story ID, and the failed acceptance passes of that story have reached the limit of three that WFST-FR-00100 states, the tool shall set them to zero. | O1; replaces WFST-FR-00097 | Critical | Test |

### Next work

| ID | Requirement | Traces to | Priority | Verification |
| --- | --- | --- | --- | --- |
| WFST-FR-00100 | The tool shall answer the next work as the first match in this order: `Ask product owner` when a question is pending, `Ask product owner` with the plan approval question when no plan approval is recorded, `Ask product owner` for the first story in plan order that is not retired or deferred and has three or more failed acceptance passes, `Story acceptance` for the first story in plan order that is ready for acceptance and whose story dependencies are done, `Hand off to developer` or `Hand off to tester` for the first task in plan order that is planned, in progress, or verified and whose dependencies are done, `Plan waiting` when a story that is not done, retired, or deferred remains, otherwise `Plan complete`. | O1; replaces WFST-FR-00035 | Critical | Test |
| WFST-FR-00101 | The next work answer for a task whose state is planned or in progress shall be `Hand off to developer`. | O1; replaces WFST-FR-00035 | Critical | Test |
| WFST-FR-00102 | The next work answer for a task whose state is verified shall be `Hand off to tester`. | O1; replaces WFST-FR-00035 | Critical | Test |
| WFST-FR-00103 | The `Ask product owner` answer for pending questions shall list every pending question in the order the questions were added, each with its question ID, item key, question text, options, and default. | O1 | Critical | Test |
| WFST-FR-00104 | The `Ask product owner` answer for the plan approval shall carry the item key `plan`, a question text that is the same for every plan, the options approve and reject, and the default approve. | O1 | Critical | Test |
| WFST-FR-00105 | The `Ask product owner` answer for failed acceptance passes shall carry the story ID as item key, the number of failed acceptance passes, the options continue, wait, and stop, and the default continue. | O1 | Critical | Test |
| WFST-FR-00106 | The `Story acceptance` answer shall carry the story ID and the re-check requirement IDs of the story. | O1 | Critical | Test |
| WFST-FR-00107 | The `Hand off to developer` answer and the `Hand off to tester` answer shall carry the task ID. | O1 | Critical | Test |
| WFST-FR-00108 | The `Plan waiting` answer shall name each task that is not done or retired, with its wait reason or the dependency that blocks it. | O1; replaces WFST-FR-00036 | Critical | Test |
| WFST-FR-00109 | The `Plan waiting` answer shall name each story that is ready for acceptance and has a story dependency that is not done, with each such story dependency and its story state. | O1; replaces WFST-FR-00036 | Critical | Test |
| WFST-FR-00110 | The `Plan complete` answer shall carry no data other than the signal. | O1 | Value adding | Test |
| WFST-FR-00114 | The tool shall order increments by the first time any story named each increment. | O1 | Critical | Test |
| WFST-FR-00115 | The tool shall order stories by the order of their increments, then by the order in which the stories were added, with stories that name no increment last in the order in which they were added. | O1 | Critical | Test |
| WFST-FR-00116 | The tool shall order tasks by the order of their increments, then by the order in which the tasks were added. | O1 | Critical | Test |
| WFST-FR-00117 | The tool shall refuse a new task whose increment no story names. | O1 | Critical | Test |
| WFST-FR-00191 | After an accepted command other than `import`, the tool shall write the gate line `Story done` with the story ID for each story, in plan order, whose state is done after the command and was not done before the command. | O1; replaces WFST-FR-00111 | Critical | Test |
| WFST-FR-00192 | After an accepted command other than `import`, the tool shall write the gate line `Increment done` with the increment ID, after every `Story done` line, for each increment, in plan order, that at least one story that is not retired names, that is done after the command, and that was not done before the command. | O1; replaces WFST-FR-00112 | Critical | Test |
| WFST-FR-00193 | The tool shall write no gate line after an `import` command, because an import brings in finished work without finishing it. | O1 | Critical | Test |

### Decisions and questions

| ID | Requirement | Traces to | Priority | Verification |
| --- | --- | --- | --- | --- |
| WFST-FR-00041 | The tool shall answer, for an item key, every recorded product owner answer that settles it. | O1 | Critical | Test |
| WFST-FR-00120 | The tool shall store each pending question with its question ID, item key, question text, options, and default. | O1; replaces WFST-FR-00042 | Critical | Test |
| WFST-FR-00121 | The tool shall refuse a new question whose question ID equals the question ID of a pending question or of a recorded answer. | O1 | Critical | Test |
| WFST-FR-00122 | When the tool records an answer that names a question ID, the tool shall remove the pending question with that question ID. | O1; replaces WFST-FR-00042 | Critical | Test |
| WFST-FR-00123 | The tool shall refuse an answer that names a question ID that is not the question ID of a pending question. | O1 | Critical | Test |
| WFST-FR-00124 | The tool shall refuse an answer whose item key differs from the item key of the pending question that the answer names. | O1 | Critical | Test |
| WFST-FR-00125 | The tool shall record each product owner answer verbatim, with its date, the asking agent, the question, the item key it settles, and the question ID when the answer names one. | O1; replaces WFST-FR-00040 | Critical | Test |
| WFST-FR-00126 | When the tool records an answer with the item key `plan` and the approval marker, the tool shall record the plan approval. | O1 | Critical | Test |
| WFST-FR-00127 | The tool shall refuse an answer with the approval marker whose item key is not `plan`. | O1 | Critical | Test |
| WFST-FR-00128 | The tool shall refuse a story ID, task ID, or requirement ID that equals `plan`. | O1 | Critical | Test |
| WFST-FR-00129 | The tool shall keep a recorded plan approval through every later command. | O1 | Critical | Test |
| WFST-FR-00139 | The tool shall refuse a new question without an option. | O1 | Critical | Test |
| WFST-FR-00140 | The tool shall refuse a new question whose default is not one of its options. | O1 | Critical | Test |
| WFST-FR-00203 | The tool shall keep every recorded product owner answer unchanged in the state file through every later command. | WFST-STORY-00005; O3 | Critical | Test |

### Security findings

| ID | Requirement | Traces to | Priority | Verification |
| --- | --- | --- | --- | --- |
| WFST-FR-00160 | The tool shall store each security finding with its finding ID, reporting agent, item, location, finding text, date, status open or closed, close reason when closed, and reopen reason when reopened. | O3; replaces WFST-FR-00043 | Value adding | Test |
| WFST-FR-00161 | The tool shall treat a reported finding as the same finding as a recorded finding, open or closed, when its location and its finding text equal those of the recorded finding. | O3; replaces WFST-FR-00044 | Value adding | Test |
| WFST-FR-00162 | The `finding find` command shall write the finding ID and status of the same finding under WFST-FR-00161, or `Finding: none` when no recorded finding is the same. | O3; replaces WFST-FR-00044 | Value adding | Test |
| WFST-FR-00163 | When the tool records a new finding, the tool shall give it the finding ID `Finding-` followed by one more than the highest finding number recorded, starting at 1. | O3 | Value adding | Test |
| WFST-FR-00164 | After the tool records a new finding, the tool shall write its finding ID before the next work answer. | O3 | Value adding | Test |
| WFST-FR-00165 | When a `finding record` command reports the same finding as a recorded finding under WFST-FR-00161, the tool shall record nothing new and write the finding ID and status of the recorded finding before the next work answer. | O3 | Value adding | Test |
| WFST-FR-00166 | The tool shall refuse a new finding whose item is not a task or a story of the plan, in any state. | O3 | Value adding | Test |
| WFST-FR-00167 | When the tool records a new finding, the tool shall stamp the finding with the current calendar date in UTC, written as `YYYY-MM-DD`. | O3 | Value adding | Test |
| WFST-FR-00168 | The `finding close` command shall set the status of the named finding to closed, store the given close reason, and drop the reopen reason. | O3 | Value adding | Test |
| WFST-FR-00169 | The tool shall refuse to close a finding ID that is not recorded. | O3 | Value adding | Test |
| WFST-FR-00170 | The tool shall refuse to close a finding whose status is closed. | O3 | Value adding | Test |
| WFST-FR-00171 | The tool shall keep a closed finding in the state file and in the status report, with its status and close reason. | O3 | Value adding | Test |
| WFST-FR-00172 | The tool shall derive the next work answer without regard to security findings. | O3 | Value adding | Test |
| WFST-FR-00173 | The `finding list` command shall write every finding on one line, in the order the tool recorded the findings, with its finding ID, status, item, location, reporting agent, date, finding text, close reason when closed, and reopen reason when reopened. | O3 | Value adding | Test |
| WFST-FR-00174 | The `finding reopen` command shall set the status of the named finding to open, drop its close reason, and store the given reopen reason. | O3 | Value adding | Test |
| WFST-FR-00175 | The tool shall refuse to reopen a finding ID that is not recorded. | O3 | Value adding | Test |
| WFST-FR-00176 | The tool shall refuse to reopen a finding whose status is open. | O3 | Value adding | Test |
| WFST-FR-00177 | The tool shall accept a retired task or a retired story as the item of a new finding. | O3 | Value adding | Test |
| WFST-FR-00178 | The tool shall label the open findings of a task `open review findings` in the output of `task show` and in the status report, so that they are not taken for security findings. | O3 | Value adding | Test |
| WFST-FR-00207 | After a `finding close` command, the tool shall write the finding ID and status of the closed finding as the result line. | O3 | Value adding | Test |
| WFST-FR-00208 | After a `finding reopen` command, the tool shall write the finding ID and status of the reopened finding as the result line. | O3 | Value adding | Test |

### Requirement coverage

| ID | Requirement | Traces to | Priority | Verification |
| --- | --- | --- | --- | --- |
| WFST-FR-00045 | The tool shall derive the stories that map to a requirement as the stories of the counted tasks of the requirement. | O3; replaces WFST-FR-00053 | Value adding | Test |
| WFST-FR-00046 | The tool shall derive an approved requirement as implemented when the requirement has at least one counted task and every counted task of the requirement is done. | O3; replaces WFST-FR-00053 | Value adding | Test |
| WFST-FR-00047 | The tool shall derive an approved requirement as verified when at least one story maps to the requirement and every story that maps to the requirement passed story acceptance. | O3; replaces WFST-FR-00053 | Value adding | Test |
| WFST-FR-00050 | The tool shall store for each requirement ID its status: draft, approved, superseded, or retired. | O3 | Critical | Test |
| WFST-FR-00051 | The tool shall refuse a new task that covers a requirement whose status is not approved. | O3 | Critical | Test |
| WFST-FR-00052 | When a requirement becomes superseded, the tool shall store the ID of the requirement that replaces it. | O3 | Critical | Test |
| WFST-FR-00054 | The tool shall refuse a new task that covers an ID that is not a requirement of the same application. | O3 | Critical | Test |
| WFST-FR-00055 | When a requirement becomes superseded, the tool shall refuse a replacement ID that equals the ID of the superseded requirement. | O3 | Critical | Test |
| WFST-FR-00056 | When a requirement becomes superseded, the tool shall refuse a replacement ID that is not an approved requirement of the same application. | O3 | Critical | Test |
| WFST-FR-00057 | The tool shall refuse a replacement ID in a requirement status change whose target status is not superseded. | O3 | Critical | Test |
| WFST-FR-00204 | The tool shall accept a requirement status change only from no status to draft, from draft to approved, from draft to retired, from approved to draft, from approved to superseded, and from approved to retired. | WFST-STORY-00001, WFST-STORY-00003; O1 | Critical | Test |

### Migration

| ID | Requirement | Traces to | Priority | Verification |
| --- | --- | --- | --- | --- |
| WFST-FR-00061 | The tool shall refuse migration input that holds a dependency on an ID that is not in the input. | O3 | Critical | Test |
| WFST-FR-00180 | The `import` command shall create the state of an empty plan from an import file in the record format of the state file. | O3; replaces WFST-FR-00060 | Critical | Test |
| WFST-FR-00181 | The tool shall accept the fields of a record in an import file in any order, and with empty fields left out. | O3 | Critical | Test |
| WFST-FR-00182 | The tool shall refuse an import file without the format version line. | O3 | Critical | Test |
| WFST-FR-00183 | The tool shall refuse an import file that breaks a rule that WFST-AR-00019, WFST-AR-00021, WFST-AR-00022, WFST-AR-00041, WFST-AR-00048, WFST-AR-00068, WFST-AR-00069, WFST-AR-00088, or WFST-AR-00096 states for the state file, other than the field order and the empty fields that WFST-FR-00181 allows. | O3 | Critical | Test |
| WFST-FR-00184 | When the tool refuses an import file, the refusal message shall name the line number of the import file and the problem found on that line. | O3 | Critical | Test |
| WFST-FR-00185 | The tool shall refuse an `import` command unless the state file is missing or holds no record. | O3 | Critical | Test |
| WFST-FR-00186 | The tool shall refuse an import file that holds a request record. | O3 | Critical | Test |
| WFST-FR-00187 | After an import, the request log shall hold only the request of the `import` command. | O3 | Critical | Test |
| WFST-FR-00188 | The tool shall keep the dates of imported answers and imported findings. | O3 | Value adding | Test |
| WFST-FR-00189 | After an import, the tool shall write `Imported:` with the number of stories, tasks, requirements, answers, questions, and findings it imported, before the next work answer. | O3 | Value adding | Test |
| WFST-FR-00190 | The tool shall refuse an import file larger than 10,485,760 bytes, before it reads the file, with a refusal message that names the file and the limit. | O3 | Critical | Test |
| WFST-FR-00194 | The tool shall refuse an import file path that holds a character of the Unicode categories Cc, Cf, Zl, or Zp. | O3 | Critical | Test |
| WFST-AR-00151 | The planner shall run an import only after the product owner has reviewed the import file. | WFST-STORY-00009; O3 | Value adding | Inspection |
| WFST-AR-00152 | The state file of the project shall hold every task, story, increment, product owner answer, and pending question of the project plan, with the IDs and task states of that plan. | WFST-STORY-00009; O3 | Value adding | Inspection |

### Duplicate identifiers

| ID | Requirement | Traces to | Priority | Verification |
| --- | --- | --- | --- | --- |
| WFST-FR-00070 | The tool shall refuse task dependencies that hold the same task ID more than once. | O1 | Value adding | Test |
| WFST-FR-00071 | The tool shall refuse covered requirements of a task that hold the same requirement ID more than once. | O1 | Value adding | Test |
| WFST-FR-00072 | The tool shall refuse a definition of done that holds the same criterion ID more than once. | O1 | Value adding | Test |
| WFST-FR-00073 | The tool shall refuse story dependencies that hold the same story ID more than once. | O1 | Value adding | Test |
| WFST-FR-00074 | The tool shall refuse re-check requirement IDs of a story that hold the same requirement ID more than once. | O1 | Value adding | Test |
| WFST-FR-00077 | The tool shall refuse a new story whose ID is already the ID of a story. | O1 | Critical | Test |
| WFST-FR-00078 | The tool shall refuse a new task whose ID is already the ID of a task. | O1 | Critical | Test |
| WFST-FR-00079 | When a requirement status change names the ID of an existing requirement, the tool shall update the status of that requirement. | O1 | Critical | Test |
| WFST-FR-00200 | The tool shall refuse a new story, task, or requirement whose ID is already the ID of an item of another kind, so that an item key names one item, as WFST-FR-00041, WFST-FR-00124, and WFST-FR-00199 require. | O1; replaces WFST-FR-00075 | Critical | Test |
| WFST-FR-00201 | When the tool refuses an ID under WFST-FR-00200, the refusal message shall name the kind and the ID of the item that already uses the ID. | O1; replaces WFST-FR-00076 | Value adding | Test |
| WFST-FR-00202 | The tool shall keep every story, task, requirement, and security finding that it has recorded in the state file, under its recorded ID, through every later command. | WFST-STORY-00001; O3 | Critical | Test |

### Security

| ID | Requirement | Traces to | Priority | Verification |
| --- | --- | --- | --- | --- |
| WFST-AR-00031 | The tool shall treat every command argument as data and pass no argument to a shell or an interpreter. | O1 | Critical | Inspection, test |
| WFST-AR-00032 | The tool shall open no network connection. | O1 | Critical | Inspection |
| WFST-AR-00033 | The tool shall refuse an identifier argument that is not 1 to 64 characters long, endpoints included, from `A-Z`, `a-z`, `0-9`, `.`, `_`, and `-`, with a letter or digit as its first character. | O1 | Critical | Test |
| WFST-AR-00034 | The tool shall refuse a text argument that is not 1 to 2000 characters long, endpoints included, that holds only whitespace, or that holds a character of the Unicode categories Cc, Cf, Zl, or Zp other than the line feeds that WFST-AR-00037 allows. | O1 | Critical | Test |
| WFST-AR-00037 | The tool shall accept line feed characters, U+000A, in the answer text of a product owner answer, so that the tool records the answer verbatim as WFST-FR-00125 requires. | O1 | Critical | Test |
| WFST-AR-00039 | The tool shall refuse every command when the `docs` directory of the application, the state file, or the status report is a symbolic link. | O1 | Critical | Test |
| WFST-AR-00046 | The tool shall check the `docs` directory, the state file, and the status report for symbolic links under WFST-AR-00039 before it reads or writes any file of the application. | O1 | Critical | Test |
| WFST-AR-00071 | When a refusal message repeats a refused value that is not a path, the tool shall show at most the first 64 characters of the value. | O1; replaces WFST-AR-00036 | Critical | Test |
| WFST-AR-00073 | The tool shall refuse an empty application directory value, so that a caller that passes an unset variable cannot change the application in the current directory. | O1 | Critical | Test |
| WFST-AR-00089 | The tool shall write files only inside the application directory given in the command. | O1; replaces WFST-AR-00030 | Critical | Test |
| WFST-AR-00090 | The tool shall read files only inside the application directory given in the command, other than the import file that an `import` command names. | O1; replaces WFST-AR-00030 | Critical | Test |
| WFST-AR-00091 | The tool shall leave the import file unchanged. | O1 | Critical | Test |
| WFST-AR-00092 | The tool shall refuse an `import` command whose import file is a symbolic link or is not a regular file. | O1 | Critical | Test |
| WFST-AR-00094 | When a refusal message repeats the path of the application directory, the `docs` directory, a file of the application, or the import file, the tool shall show the full path, so that the caller can act on it. | O1; replaces WFST-AR-00072 | Value adding | Test |
| WFST-AR-00097 | The tool shall refuse, before it saves the state, a command whose normalized command would break a rule that the tool applies to the request log of the state file, so that no command saves a state file that the tool refuses to read. | O1 | Critical | Test |
| WFST-AR-00098 | When a refusal message repeats a refused value or a path, the tool shall escape each character of the Unicode categories Cc, Cf, Zl, and Zp and each backslash in it, and no other character, so that the value shows as typed and a literal escape sequence in the value cannot pass for an escaped character. | O1; replaces WFST-AR-00035 | Critical | Test |
| WFST-AR-00167 | The tool shall offer no command, flag, environment variable, or other caller input that makes a write or a directory sync of the tool fail on purpose. | O1 | Critical | Inspection |

### Agent integration

| ID | Requirement | Traces to | Priority | Verification |
| --- | --- | --- | --- | --- |
| WFST-AR-00119 | A guard shall check every shell command that the orchestrator, the planner, or the architect requests, before the command runs. | O1 | Critical | Test |
| WFST-AR-00120 | The guard of WFST-AR-00119 shall refuse the command when the guard script is missing, its parser is missing, its input cannot be parsed, the role it guards is unknown, the project directory is unset or not an absolute path, or the command holds a NUL character. | O1 | Critical | Test |
| WFST-AR-00121 | The guard of WFST-AR-00119 shall allow a shell command only when it is a single command whose first word is the absolute path of the release build of the tool inside the project directory, or the architect command that WFST-AR-00124 allows. | O1 | Critical | Test |
| WFST-AR-00122 | The guard of WFST-AR-00119 shall allow only words separated by spaces and built from letters, digits, the characters `_`, `.`, `/`, `:`, `,`, `+`, `@`, `%`, and `-`, single-quoted strings that hold no apostrophe, and `\'` outside quotes, and refuse every other character outside single quotes, `=` included, a tab, a line feed outside quotes, an unclosed quote, and a single quote directly after a closing single quote, so that the shell, bash or zsh with any of its options, expands and chains nothing. | O1 | Critical | Test |
| WFST-AR-00124 | The guard of WFST-AR-00119 shall allow the architect only the tool commands `help`, `version`, `req status`, and the commands that do not change the state, and the command `git show HEAD:<app>/docs/REQUIREMENTS.md`. | O1 | Critical | Test |
| WFST-AR-00125 | The guard of WFST-AR-00119 shall refuse a command in which a `--by` word is not followed by the name of the role that requests the command. | O1 | Critical | Test |
| WFST-AR-00126 | A guard shall refuse every agent edit, through the file write and edit tools, whose resolved file path or resolved notebook path lies outside the resolved project directory, has a component `.claude`, `.git`, `.idea`, or `.vscode` relative to the project directory, lies under `devtools/target`, or names a file called `PLAN_STATE.txt`, `PLAN_STATUS.md`, `CLAUDE.md`, `CLAUDE.local.md`, `.mcp.json`, or `.envrc`, with names compared without regard to case, so that no agent can change the state files, run code outside its guards, or switch off its guards. | O1 | Critical | Test |
| WFST-AR-00128 | The guard of WFST-AR-00119 shall refuse a command longer than 16,384 bytes before it splits the command into words. | O1 | Critical | Test |
| WFST-AR-00129 | The guard of WFST-AR-00119 shall check the command with every trailing line feed that the command holds. | O1 | Critical | Test |
| WFST-AR-00130 | The write guard of WFST-AR-00126 shall resolve the file path, the notebook path, and the project directory to absolute paths without `.` or `..` components or repeated slashes, following the symbolic links of the parts that exist. | O1 | Critical | Test |
| WFST-AR-00131 | The write guard of WFST-AR-00126 shall refuse the edit when its parser is missing, its input cannot be parsed, the edit names no path, a path is not a string, is not absolute, or holds a line feed or a NUL character, a path cannot be resolved, the guard argument is given and is not `docs-only`, or the project directory is unset or not an absolute path. | O1 | Critical | Test |
| WFST-AR-00132 | For the business-analyst, the architect, and the planner, the write guard of WFST-AR-00126 shall also refuse an edit whose resolved path relative to the project directory is not of the form `<app>/docs/<file path>`, where `<app>` is one directory directly under the project directory and `docs` is matched with case, or whose file name does not end in `.md` or `.txt`. | O1 | Critical | Test |
| WFST-AR-00133 | The guard of WFST-AR-00119 shall refuse a `--app` value or a `--file` value that is empty, is an absolute path, starts with `-`, or has a `..` component. | O1 | Critical | Test |
| WFST-AR-00211 | The guard of WFST-AR-00119 shall allow the orchestrator only the tool commands `task state`, `task update`, `answer record`, `finding record`, `finding close`, `finding reopen`, `acceptance record`, `help`, `version`, and the commands that do not change the state. | WFST-STORY-00008; O1; replaces WFST-AR-00134 | Critical | Test |
| WFST-AR-00135 | The guard of WFST-AR-00119 shall allow the planner only the tool commands `story add`, `story defer`, `story retire`, `story bring-back`, `story reopen`, `task add`, `task update`, `task state`, `question add`, `import`, `help`, `version`, and the commands that do not change the state, so that only the product owner gates approve a requirement or the plan. | O1; replaces WFST-AR-00123 | Critical | Test |
| WFST-AR-00137 | When the orchestrator runs as the main session agent, the guard of WFST-AR-00119 run with the orchestrator role shall check only the shell commands that the main session agent requests, shall leave a shell command that a subagent of the type architect, business-analyst, developer, planner, reviewer, or tester requests to the guards of that subagent, and shall refuse a shell command that a subagent of any other type or of no type requests. | O1 | Critical | Test |
| WFST-TR-00213 | The automated tests of the guards shall hold allowed and refused cases for each rule of WFST-AR-00119 to WFST-AR-00122, WFST-AR-00124 to WFST-AR-00126, WFST-AR-00128 to WFST-AR-00133, WFST-AR-00135, WFST-AR-00137, and WFST-AR-00211. | O5; replaces WFST-TR-00186 | Critical | Test run |
| WFST-AR-00175 | The orchestrator shall route the agents by the next work answer of the tool after each command that changes the state, and by the next step signal of the agent between those commands. | WFST-STORY-00008; O4; replaces WFST-AR-00145 | Critical | Inspection |
| WFST-AR-00146 | No agent definition shall restate a rule of the state machine that the tool enforces. | WFST-STORY-00008; O1 | Critical | Inspection |
| WFST-AR-00147 | The developer, the tester, and the reviewer shall run only the tool commands that do not change the state. | WFST-STORY-00008; O1 | Critical | Inspection |
| WFST-AR-00148 | Every agent shall change the state file and the status report only through tool commands. | WFST-STORY-00008; O1 | Critical | Inspection, test |
| WFST-AR-00149 | The orchestrator shall record a plan approval only from a product owner answer that approves the plan. | WFST-STORY-00008; O1 | Critical | Inspection |
| WFST-AR-00212 | The orchestrator shall close or reopen a security finding only on a recorded product owner answer that closes or reopens that finding. | WFST-STORY-00008; O1 | Critical | Inspection |
| WFST-AR-00150 | The architect shall set a requirement status other than draft only on a product owner answer at the requirement approval gate for that requirement. | WFST-STORY-00008; O1 | Critical | Inspection |
| WFST-AR-00178 | Every agent shall take requirements only from `<app>/docs/REQUIREMENTS.md`, `<app>/docs/USER_STORIES.md`, and the product owner answers that the tool records. | WFST-STORY-00008; O1 | Critical | Inspection |
| WFST-AR-00179 | Every agent shall report, in a "Requirement conflicts" section of its output, each statement in another file that conflicts with a requirement or states a rule that no requirement covers, with the file, the line, the quoted text, and the requirement ID or "no requirement". | WFST-STORY-00008; O1 | Critical | Inspection |
| WFST-AR-00180 | No agent shall change a file to resolve a conflict that WFST-AR-00179 reports without a product owner answer about that conflict. | WFST-STORY-00008; O1 | Critical | Inspection |
| WFST-AR-00181 | The orchestrator shall relay each conflict that WFST-AR-00179 reports to the product owner before the next action of the output that reports it. | WFST-STORY-00008; O1 | Critical | Inspection |
| WFST-AR-00182 | The architect shall report each design decision in `<app>/docs/DESIGN.md` that traces to no requirement as a conflict under WFST-AR-00179. | WFST-STORY-00008; O1 | Critical | Inspection |

### Build and quality

| ID | Requirement | Traces to | Priority | Verification |
| --- | --- | --- | --- | --- |
| WFST-TR-00081 | Each scenario in the scenario table of the state machine draft that uses a tool command shall have an automated test of those tool commands that passes. | O2; replaces WFST-AR-00081 | Critical | Test run |
| WFST-AR-00100 | The build checks of the tool shall run in the pinned tool image of the repository. | O5 | Critical | Inspection |
| WFST-AR-00101 | The build checks shall check the shared advisory exception list, and the advisories and licenses of the locked dependencies of the tool, before any code of the tool compiles. | O5 | Critical | Inspection, test run |
| WFST-AR-00102 | The build checks shall fail on a formatting difference, a lint warning in any target, or a failing test of the tool. | O2 | Critical | Test run |
| WFST-AR-00103 | The build checks shall build and test the tool with the locked dependency versions. | O5 | Critical | Inspection |
| WFST-AR-00104 | The crate of the tool shall declare the license of the repository, Apache-2.0. | O5 | Critical | Inspection |
| WFST-AR-00110 | When a branch changes the program code of the tool, its crate manifest, or its dependency lock file, the branch shall set the package version, written MAJOR.MINOR.PATCH, higher than the version on the base branch. | O5 | Value adding | Test run |
| WFST-AR-00187 | The version check script `devtools/scripts/check_version.sh` shall exit with status 0 when WFST-AR-00110 holds, 1 when WFST-AR-00110 is broken, and 2 on a usage or input error, a base ref that starts with `-` included. | O5; replaces WFST-AR-00112 | Value adding | Test |
| WFST-TR-00140 | Each task state change that WFST-FR-00013 allows, and each task state change that WFST-FR-00013 refuses, shall have an automated test. | WFST-STORY-00007; O1; replaces WFST-AR-00140 | Critical | Test run |
| WFST-TR-00141 | Each transition of the story state diagram of the state machine draft, and each story change that WFST-FR-00031, WFST-FR-00080, WFST-FR-00084, WFST-FR-00090, or WFST-FR-00091 refuses, shall have an automated test. | WFST-STORY-00007; O1; replaces WFST-AR-00141 | Critical | Test run |
| WFST-TR-00142 | Each requirement status change that WFST-FR-00204 allows, and each requirement status change that WFST-FR-00204 refuses, shall have an automated test. | WFST-STORY-00007; O1; replaces WFST-AR-00142 | Critical | Test run |
| WFST-TR-00143 | The automated tests of the tool shall run with one command that exits with a non-zero status when any test fails. | WFST-STORY-00007; O2; replaces WFST-AR-00143 | Critical | Test run |
| WFST-TR-00144 | An automated test shall fail when the scenario table of the state machine draft holds a scenario that uses a tool command and that no automated test names. | WFST-STORY-00007; O2; replaces WFST-AR-00144 | Critical | Test |
| WFST-TR-00153 | Each automated test of the tool shall write test files only inside a test directory that the test created. | O2; replaces WFST-AR-00153 | Value adding | Inspection, test |
| WFST-TR-00154 | When the test directory of WFST-TR-00153 exists before the test creates it, the test shall fail before it writes any test file. | O2; replaces WFST-AR-00154 | Value adding | Test |
| WFST-TR-00155 | The test directory of WFST-TR-00153 shall grant access only to the user who runs the tests. | O2; replaces WFST-AR-00155 | Value adding | Test |
| WFST-TR-00156 | The automated tests of the tool shall choose each test directory path so that another local user cannot create that path before the test does. | O2; replaces WFST-AR-00156 | Value adding | Inspection |
| WFST-AR-00176 | A tool image run shall run the build checks of the tool, the automated tests included, on a host whose container engine is rootless Docker. | WFST-STORY-00007; O2; product owner answer of 2026-12-04 under WFST-AR-00172 | Critical | Test run |
| WFST-TR-00177 | Every file and directory that a tool image run of the automated tests of the tool creates on the host, outside the storage that the container engine manages, shall belong to the host user. | WFST-STORY-00007; O2; replaces WFST-AR-00177 | Value adding | Test |

The repository-wide requirements GEDT-AR-00032, GEDT-AR-00033, GEDT-AR-00049, and GEDT-AR-00053 apply to the tool.

### Superseded requirements

Superseded IDs are never reused.

| ID | Previous text | Replaced by | Date | Source |
| --- | --- | --- | --- | --- |
| WFST-AR-00002 | The tool shall take the application directory as an argument of every command. | WFST-AR-00074 | 2026-11-30 | Product owner request of 2026-11-30: `version` and `help` take no application directory |
| WFST-AR-00003 | The tool shall exit with status 0 after an accepted command, and with a non-zero status after a refused command. | WFST-AR-00006, WFST-AR-00007, WFST-AR-00008, WFST-AR-00009 | 2026-11-30 | Product owner decision 5 of 2026-11-30: exit status by HTTP status class |
| WFST-AR-00005 | The tool shall write the result of every accepted command to standard output, as zero or more gate lines followed by one next-step signal or the requested data. | WFST-AR-00159 | 2026-12-03 | Change-request-21 of the WFST-STORY-00004 acceptance pass, product owner answer of 2026-12-03: a result line stands before the gate lines |
| WFST-AR-00007 | The tool shall exit with status 2 after an accepted command whose state file the tool saved and whose status report write or directory sync failed. | WFST-AR-00162, WFST-AR-00163 | 2026-12-03 | Change-request-23 of the WFST-STORY-00006 acceptance pass, product owner answer of 2026-12-03: the status report write failure is verified by inspection |
| WFST-AR-00009 | The tool shall exit with status 5 after a system error that stops a command before the tool saves the state file. | WFST-AR-00210 | 2026-12-04 | Product owner decision of 2026-12-04: exit status 5 after a system error is verified by inspection, because a test run under user ID 0 cannot cause the permission failure |
| WFST-AR-00020 | Each scenario in the scenario table of the state machine draft shall have an automated test that passes. | WFST-AR-00081 | 2026-11-30 | Product owner decision of 2026-11-30: scenarios without a tool command are tested in the agent integration work item |
| WFST-AR-00024 | The status report shall hold, in this order: the line of WFST-AR-00015, the next work answer, the pending questions, the increments with their done state, the stories with their story state, the tasks with their state, wait reason, and dependencies, the coverage of each approved requirement, and every product owner answer. | WFST-AR-00085 | 2026-12-01 | Security findings work item, product owner decision 4 of 2026-11-30: closed findings stay in the report |
| WFST-AR-00030 | The tool shall read and write files only inside the application directory given in the command. | WFST-AR-00089, WFST-AR-00090 | 2026-12-01 | Migration work item, product owner decision 1 of 2026-12-01: `import` reads a file the caller names |
| WFST-AR-00035 | When a refusal message repeats a refused value, the tool shall escape the value. | WFST-AR-00098 | 2026-12-01 | Migration test pass, Defect-13: only control and invisible characters are escaped, so a path shows as typed |
| WFST-AR-00036 | When a refusal message repeats a refused value, the tool shall show at most the first 64 characters of the value. | WFST-AR-00071, WFST-AR-00072 | 2026-11-30 | Command line review under Change-request-3: a cut path is hard to act on, and a Linux path is at most 4096 bytes |
| WFST-AR-00051 | The tool shall choose the status code of WFST-AR-00050 by the kind of refusal: 400 Bad Request for invalid arguments, 403 Forbidden for a symbolic link, a file that is not a regular file, or a `docs` directory replaced during the command, 404 Not Found for a named item or path that does not exist, 409 Conflict for a rule of the state machine or a request ID clash, 422 Unprocessable Content for a broken state file, and 500 Internal Server Error for a system error. | WFST-AR-00117 | 2026-12-02 | Product owner decision 2 of 2026-12-02: 403 for a caller that may not change the state |
| WFST-AR-00059 | The tool shall offer the commands that do not change the state: `next`, `report`, `task show`, `story show`, `answer find`, and `question list`. | WFST-AR-00083 | 2026-12-01 | Security findings work item: `finding find` and `finding list` |
| WFST-AR-00060 | The tool shall offer the commands that change the state: `story add`, `story defer`, `story retire`, `story bring-back`, `story reopen`, `task add`, `task state`, `acceptance record`, `question add`, `answer record`, and `req status`. | WFST-AR-00082 | 2026-11-30 | Product owner decision of 2026-11-30: `task update` for re-plans |
| WFST-AR-00063 | After an accepted command that changes the state, the tool shall write the gate lines, then the next work answer. | WFST-AR-00160 | 2026-12-03 | Change-request-21 of the WFST-STORY-00004 acceptance pass, product owner answer of 2026-12-03: a result line stands before the gate lines |
| WFST-AR-00082 | The tool shall offer the commands that change the state: `story add`, `story defer`, `story retire`, `story bring-back`, `story reopen`, `task add`, `task update`, `task state`, `acceptance record`, `question add`, `answer record`, and `req status`. | WFST-AR-00084 | 2026-12-01 | Security findings work item: `finding record`, `finding close`, and `finding reopen` |
| WFST-AR-00072 | When a refusal message repeats the path of the application directory, the `docs` directory, or a file of the application, the tool shall show the full path, so that the caller can act on it. | WFST-AR-00094 | 2026-12-01 | Product owner decision of 2026-12-01: the import file path is shown in full too |
| WFST-AR-00083 | The tool shall offer the commands that do not change the state: `next`, `report`, `task show`, `story show`, `answer find`, `question list`, `finding find`, and `finding list`. | WFST-AR-00116 | 2026-12-02 | Product owner decision 1 of 2026-12-02: `revision` |
| WFST-AR-00084 | The tool shall offer the commands that change the state: `story add`, `story defer`, `story retire`, `story bring-back`, `story reopen`, `task add`, `task update`, `task state`, `acceptance record`, `question add`, `answer record`, `req status`, `finding record`, `finding close`, and `finding reopen`. | WFST-AR-00093 | 2026-12-01 | Migration work item: `import` |
| WFST-AR-00123 | The guard of WFST-AR-00119 shall allow the orchestrator and the planner every command of the tool. | WFST-AR-00134, WFST-AR-00135 | 2026-12-02 | Change-request-20, Finding-39: the planner could approve a requirement or the plan, bypassing the product owner gates |
| WFST-AR-00127 | Automated tests shall run with allowed and refused cases for each rule of WFST-AR-00119 to WFST-AR-00126 and WFST-AR-00128 to WFST-AR-00133. | WFST-AR-00136 | 2026-12-02 | Change-request-20: cited the superseded WFST-AR-00123 |
| WFST-AR-00145 | The orchestrator shall route the agents by the next work answer of the tool. | WFST-AR-00175 | 2026-12-04 | Task-15 deviation list, Deviation-1 and Note-1, product owner decision of 2026-12-04: the tool never names the reviewer as the next agent and never sends a failed acceptance to the planner, so those steps follow the agent reports |
| WFST-AR-00165 | When a test fails under WFST-AR-00164, the failure message shall name the cause and the test filter of WFST-AR-00166. | WFST-AR-00174 | 2026-12-03 | Change-request-25, product owner answer "Option A" of 2026-12-03: no test run as uid 0, so no skip filter |
| WFST-TR-00138 | Automated tests shall run with allowed and refused cases for each rule of WFST-AR-00119 to WFST-AR-00122, WFST-AR-00124 to WFST-AR-00126, WFST-AR-00128 to WFST-AR-00135, and WFST-AR-00137. | WFST-TR-00186 | 2026-12-04 | Product owner decision of 2026-12-04 |
| WFST-AR-00112 | The version check of WFST-AR-00111 shall exit with status 0 when WFST-AR-00110 holds, 1 when WFST-AR-00110 is broken, and 2 on a usage or input error, a base ref that starts with `-` included. | WFST-AR-00187 | 2026-12-04 | Product owner decision of 2026-12-04 |
| WFST-AR-00081 | Each scenario in the scenario table of the state machine draft that uses a tool command shall have an automated test of those tool commands that passes. | WFST-TR-00081 | 2026-12-04 | Product owner decision of 2026-12-04: a requirement purely about tests takes the TR type |
| WFST-AR-00115 | Text removed. | WFST-TR-00115 | 2026-12-04 | Product owner decision of 2026-12-04: a requirement purely about tests takes the TR type |
| WFST-AR-00138 | Automated tests shall run with allowed and refused cases for each rule of WFST-AR-00119 to WFST-AR-00122, WFST-AR-00124 to WFST-AR-00126, WFST-AR-00128 to WFST-AR-00135, and WFST-AR-00137. | WFST-TR-00138 | 2026-12-04 | Product owner decision of 2026-12-04: a requirement purely about tests takes the TR type |
| WFST-AR-00140 | Each task state change that WFST-FR-00013 allows, and each task state change that WFST-FR-00013 refuses, shall have an automated test. | WFST-TR-00140 | 2026-12-04 | Product owner decision of 2026-12-04: a requirement purely about tests takes the TR type |
| WFST-AR-00141 | Each transition of the story state diagram of the state machine draft, and each story change that WFST-FR-00031, WFST-FR-00080, WFST-FR-00084, WFST-FR-00090, or WFST-FR-00091 refuses, shall have an automated test. | WFST-TR-00141 | 2026-12-04 | Product owner decision of 2026-12-04: a requirement purely about tests takes the TR type |
| WFST-AR-00142 | Each requirement status change that WFST-FR-00204 allows, and each requirement status change that WFST-FR-00204 refuses, shall have an automated test. | WFST-TR-00142 | 2026-12-04 | Product owner decision of 2026-12-04: a requirement purely about tests takes the TR type |
| WFST-AR-00143 | The automated tests of the tool shall run with one command that exits with a non-zero status when any test fails. | WFST-TR-00143 | 2026-12-04 | Product owner decision of 2026-12-04: a requirement purely about tests takes the TR type |
| WFST-AR-00144 | An automated test shall fail when the scenario table of the state machine draft holds a scenario that uses a tool command and that no automated test names. | WFST-TR-00144 | 2026-12-04 | Product owner decision of 2026-12-04: a requirement purely about tests takes the TR type |
| WFST-AR-00153 | Each automated test of the tool shall write test files only inside a test directory that the test created. | WFST-TR-00153 | 2026-12-04 | Product owner decision of 2026-12-04: a requirement purely about tests takes the TR type |
| WFST-AR-00154 | When the test directory of WFST-AR-00153 exists before the test creates it, the test shall fail before it writes any test file. | WFST-TR-00154 | 2026-12-04 | Product owner decision of 2026-12-04: a requirement purely about tests takes the TR type |
| WFST-AR-00155 | The test directory of WFST-AR-00153 shall grant access only to the user who runs the tests. | WFST-TR-00155 | 2026-12-04 | Product owner decision of 2026-12-04: a requirement purely about tests takes the TR type |
| WFST-AR-00156 | The automated tests of the tool shall choose each test directory path so that another local user cannot create that path before the test does. | WFST-TR-00156 | 2026-12-04 | Product owner decision of 2026-12-04: a requirement purely about tests takes the TR type |
| WFST-AR-00162 | The tool shall exit with status 2 after an accepted command whose state file the tool saved and whose directory sync failed. | WFST-AR-00184 | 2026-12-04 | Product owner decision of 2026-12-04, option B: a test run under user ID 0 cannot make the directory sync fail, so the exit status 2 test moves to the status report write of WFST-AR-00185 |
| WFST-AR-00163 | The tool shall exit with status 2 after an accepted command whose state file the tool saved and whose status report write failed. | WFST-AR-00185 | 2026-12-04 | Product owner decision of 2026-12-04, option B: the read-only mount of WFST-TR-00183 makes the status report write fail under any user ID |
| WFST-AR-00164 | Each automated test that needs the tool to exit with status 2 shall fail when the test run cannot cause the failed write that leads to exit status 2. | WFST-TR-00164 | 2026-12-04 | Product owner decision of 2026-12-04: a requirement purely about tests takes the TR type |
| WFST-AR-00174 | When a test fails under WFST-AR-00164, the failure message shall name the cause. | WFST-TR-00174 | 2026-12-04 | Product owner decision of 2026-12-04: a requirement purely about tests takes the TR type |
| WFST-AR-00185 | The tool shall exit with status 2 after an accepted command whose state file the tool saved and whose status report write failed. | WFST-AR-00209 | 2026-12-04 | Product owner decision of 2026-12-04: exit status 2 after a failed status report write is verified by inspection, because a test run under user ID 0 cannot make the write fail |
| WFST-AR-00134 | The guard of WFST-AR-00119 shall allow the orchestrator only the tool commands `task state`, `task update`, `answer record`, `finding record`, `acceptance record`, `help`, `version`, and the commands that do not change the state. | WFST-AR-00211 | 2026-12-06 | Product owner decision of 2026-12-06, option 2: the orchestrator closes and reopens security findings on a product owner answer |
| WFST-TR-00186 | The automated tests of the guards shall hold allowed and refused cases for each rule of WFST-AR-00119 to WFST-AR-00122, WFST-AR-00124 to WFST-AR-00126, WFST-AR-00128 to WFST-AR-00135, and WFST-AR-00137. | WFST-TR-00213 | 2026-12-06 | Product owner decision of 2026-12-06: cited the superseded WFST-AR-00134 |
| WFST-AR-00177 | Every file and directory that a tool image run of the automated tests of the tool creates on the host, outside the storage that the container engine manages, shall belong to the host user. | WFST-TR-00177 | 2026-12-04 | Product owner decision of 2026-12-04: a requirement purely about tests takes the TR type |
| WFST-AR-00173 | Every file and directory that a tool image run of the automated tests of the tool creates on the host shall belong to the host user. | WFST-AR-00177 | 2026-12-04 | Product owner answer of 2026-12-04 under WFST-AR-00172: builds and tests run in Docker, rootless Docker included, with a container uid other than 0; rootless Docker keeps its own storage under subordinate uids |
| WFST-FR-00001 | When a state-changing command arrives with a request ID that the tool already applied, the tool shall leave the state unchanged and return the result of the first run. | WFST-FR-00003, WFST-FR-00004 | 2026-11-30 | Product owner decision 6 of 2026-11-30: replay only for the same normalized command |
| WFST-FR-00010 | The tool shall store for each task its ID, story, kind, increment, dependencies, definition of done, state, wait reason, changed files with a one-line summary per file, and open findings. | WFST-FR-00009 | 2026-11-29 | Product owner decision 3 of 2026-11-29: add covered requirements |
| WFST-FR-00030 | The tool shall derive an increment as done when every story in it is done or retired and every cleanup task of its retired stories is done. | WFST-FR-00032 | 2026-11-29 | Product owner decision 1 of 2026-11-29: cleanup tasks belong to an active story |
| WFST-FR-00035 | The tool shall answer the next work as the first match in this order: `Ask product owner` when a question is pending, `Ask product owner` with a plan approval question when no plan approval is recorded, `Story acceptance` for the first story in plan order that is ready for acceptance whose story dependencies are done, `Hand off to developer` for the first task in plan order that is planned, in progress, or verified and whose dependencies are done, `Plan waiting` when tasks remain that cannot start, otherwise `Plan complete`. | WFST-FR-00100, WFST-FR-00101, WFST-FR-00102 | 2026-11-29 | Product owner decisions of 2026-11-29, items 4, 5, and 10: tester for verified tasks, blocked acceptance, third failed pass |
| WFST-FR-00036 | The `Plan waiting` answer shall name each task that cannot start, with its wait reason or the dependency that blocks it. | WFST-FR-00108, WFST-FR-00109 | 2026-11-29 | Product owner decisions of 2026-11-29, items 5 and 7: blocked stories named |
| WFST-FR-00037 | When an accepted command makes a story done, the tool shall write the gate line `Story done` with the story ID before the next-step signal. | WFST-FR-00111 | 2026-11-29 | Product owner decision of 2026-11-29, item 8: state before and after the command |
| WFST-FR-00038 | When an accepted command makes an increment done, the tool shall write the gate line `Increment done` with the increment ID after every `Story done` line. | WFST-FR-00112 | 2026-11-29 | Product owner decision of 2026-11-29, item 8: any command, no gate for an all-retired increment |
| WFST-FR-00040 | The tool shall record each product owner answer verbatim, with its date, the asking agent, the question, and the item key it settles. | WFST-FR-00125 | 2026-11-29 | Product owner decision of 2026-11-29, item 1: question ID |
| WFST-FR-00042 | The tool shall store pending questions with their options and default, and remove a question when its answer is recorded. | WFST-FR-00120, WFST-FR-00122 | 2026-11-29 | Product owner decision of 2026-11-29, item 1: question ID |
| WFST-FR-00043 | The tool shall store security findings recorded for later, with the reporting agent, the task, and the date. | WFST-FR-00160 | 2026-12-01 | Product owner decisions 2 to 4 of 2026-11-30: finding IDs, a task or story item, closing with a reason |
| WFST-FR-00044 | The tool shall answer, for a finding text and location, whether the same finding is already recorded. | WFST-FR-00161, WFST-FR-00162 | 2026-12-01 | Product owner decision 1 of 2026-11-30: same location and text, closed findings included |
| WFST-FR-00053 | The tool shall derive, for each approved requirement, implemented when every task that covers it is done, and verified when every story that maps to it passed story acceptance. | WFST-FR-00045, WFST-FR-00046, WFST-FR-00047 | 2026-11-29 | Product owner decision 3 of 2026-11-29: coverage ignores retired tasks |
| WFST-FR-00060 | The tool shall create the state of an existing plan from structured input that lists its stories, tasks, dependencies, states, wait reasons, and recorded answers. | WFST-FR-00180 | 2026-12-01 | Migration work item, product owner decision 1 of 2026-12-01: `import` in the state file record format |
| WFST-FR-00075 | The tool shall refuse a new story, task, or requirement whose ID is already the ID of an item of another kind, so that an item key names one item, as WFST-FR-00041, WFST-FR-00097, and WFST-FR-00124 require. | WFST-FR-00200 | 2026-12-02 | Review of agent integration step 3, Finding-49: cited the superseded WFST-FR-00097 |
| WFST-FR-00076 | When the tool refuses an ID under WFST-FR-00075, the refusal message shall name the kind and the ID of the item that already uses the ID. | WFST-FR-00201 | 2026-12-02 | Review of agent integration step 3, Finding-49: cited the superseded WFST-FR-00075 |
| WFST-FR-00097 | When the tool records a product owner answer whose item key is a story ID, the tool shall set the failed acceptance passes of that story to zero. | WFST-FR-00199 | 2026-12-02 | Change-request-18, Defect-25 and Defect-35: any answer about a story reset the count, so the failed acceptance question was never asked |
| WFST-FR-00111 | After an accepted command, the tool shall write the gate line `Story done` with the story ID for each story, in plan order, whose state is done after the command and was not done before the command. | WFST-FR-00191 | 2026-12-01 | Migration test pass, Defect-11: an import raises no gate lines |
| WFST-FR-00112 | After an accepted command, the tool shall write the gate line `Increment done` with the increment ID, after every `Story done` line, for each increment, in plan order, that at least one story that is not retired names, that is done after the command, and that was not done before the command. | WFST-FR-00192 | 2026-12-01 | Migration test pass, Defect-11: an import raises no gate lines |

### Retired requirements

Retired IDs are never reused.

| ID | Previous text | Date | Source |
| --- | --- | --- | --- |
| WFST-AR-00166 | One test filter, added to the test command of WFST-AR-00143, shall leave out exactly the tests of WFST-AR-00164. | 2026-12-03 | Change-request-25, product owner answer "Option A" of 2026-12-03: no test run as uid 0, so no skip filter |
| WFST-AR-00168 | Each automated test that needs the tool to exit with status 5 under WFST-AR-00009 shall fail when the test run cannot cause the system error that leads to exit status 5. | 2026-12-03 | Change-request-24 rejected at its approval gate, product owner answer "Option A" of 2026-12-03 |
| WFST-AR-00169 | One test filter, added to the test command of WFST-AR-00143, shall leave out exactly the tests of WFST-AR-00164 and WFST-AR-00168. | 2026-12-03 | Change-request-24 rejected at its approval gate, product owner answer "Option A" of 2026-12-03 |
| WFST-AR-00170 | When a test fails under WFST-AR-00164, the failure message shall name the cause and the test filter of WFST-AR-00169. | 2026-12-03 | Change-request-24 rejected at its approval gate, product owner answer "Option A" of 2026-12-03 |
| WFST-AR-00171 | Each run of the automated tests of the tool shall run the tests under a user ID other than 0. | 2026-12-04 | Product owner decision of 2026-12-04, option B: the exit status 2 test uses the read-only mount of WFST-TR-00183, which fails under any user ID, so the tests need no user ID other than 0 |
| WFST-AR-00172 | When a tool image run cannot start the automated tests of the tool under a user ID other than 0, the tool image run shall refuse to start the tests, with a message that names the cause. | 2026-12-04 | Product owner decision of 2026-12-04, option B: the exit status 2 test uses the read-only mount of WFST-TR-00183, which fails under any user ID, so the tests need no user ID other than 0 |
| WFST-TR-00183 | Each tool image run of the automated tests of the tool shall mount a read-only file over the status report path of a test application whose `docs` directory is writable, so that a test can make the status report write fail under any user ID, 0 included. | 2026-12-04 | Product owner decision of 2026-12-04: remove the requirement to mount a read-only file |
| WFST-TR-00164 | Each automated test that needs the tool to exit with status 2 shall fail when the test run cannot cause the failed write that leads to exit status 2. | 2026-12-04 | Product owner decision of 2026-12-04: exit status 2 after a failed status report write is verified by inspection, because a test run under user ID 0 cannot make the write fail; no automated test needs exit status 2 |
| WFST-TR-00174 | When a test fails under WFST-TR-00164, the failure message shall name the cause. | 2026-12-04 | Product owner decision of 2026-12-04: exit status 2 after a failed status report write is verified by inspection, because a test run under user ID 0 cannot make the write fail; WFST-TR-00164 is retired |
| WFST-AR-00099 | Text removed. | 2026-12-04 | Product owner decision of 2026-12-04 |
| WFST-AR-00105 | Text removed. | 2026-12-04 | Product owner decision of 2026-12-04 |
| WFST-AR-00106 | Text removed. | 2026-12-04 | Product owner decision of 2026-12-04 |
| WFST-AR-00107 | Text removed. | 2026-12-04 | Product owner decision of 2026-12-04 |
| WFST-AR-00108 | Text removed. | 2026-12-04 | Product owner decision of 2026-12-04 |
| WFST-AR-00109 | Text removed. | 2026-12-04 | Product owner decision of 2026-12-04 |
| WFST-AR-00111 | Text removed. | 2026-12-04 | Product owner decision of 2026-12-04 |
| WFST-AR-00113 | Text removed. | 2026-12-04 | Product owner decision of 2026-12-04 |
| WFST-AR-00114 | Text removed. | 2026-12-04 | Product owner decision of 2026-12-04 |
| WFST-TR-00115 | Text removed. | 2026-12-04 | Product owner decision of 2026-12-04 |

## Interfaces

| Interface | Direction | Content | Error handling |
| --- | --- | --- | --- |
| Command line | Agent to tool | One command with named flags, the application directory, and a request ID for state-changing commands | Exit status 4 or 5 with an HTTP-style status line on standard error; exit status 2 when only the status report or directory sync failed |
| Import file | Planner to tool, read only | Records in the state file format, read leniently, for an empty plan | `import` refused with the line number and the problem; state unchanged |
| Standard output | Tool to agent | One `key: value` item per line: the result line, the gate lines, and the next work answer, or the requested data | None; written only for accepted commands |
| State file | Tool only | Complete workflow state of one application | Unchanged after a refused or interrupted command |
| Status report | Tool to agents and product owner | Human-readable view of the state file | Regenerated after every accepted state change |
| Tool image run | Caller to the tool image, for the automated tests | Test command, on rootless Docker, WFST-AR-00176 | A failing test fails the test command, WFST-TR-00143 |

## Backwards compatibility

- WFST-FR-00180 moves that state into the tool from an import file that the planner agent prepares and the product owner reviews, in a later step.
- The tool does not read `PLAN.md`; the plan content in it stays with the planner agent.

## Feature interaction

- The orchestrator sends task state changes, records product owner answers, story acceptance results, and security findings recorded for later, closes and reopens security findings on a product owner answer, and routes the next work.
- The planner creates and changes stories, tasks, and its questions, re-plans, applies decisions, and imports an existing plan.
- The architect sets requirement status after the product owner approves or rejects at the requirement approval gate.
- The developer, tester, and reviewer run only read-only commands: they read their task and the recorded answers that settle an item before they raise it, and check a security finding with `finding find` before they report it.
- The business-analyst reads the status report.
- The [state machine draft](proposed_statemachine_draft.md) describes each use in its Workflow state tool section.

## Requirements to be tested

- Every requirement in this document with Test or Test run as verification.
- Every scenario in the scenario table of the state machine draft that uses a tool command, through WFST-TR-00081.
- Scenarios without a tool command are tested in the agent integration work item.

## Legacy test case updates

- None; the tool has no earlier tests.
