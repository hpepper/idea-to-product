# Devtools

Notice There is so much slob going on here...
- apparently claude by default run agents in a sandbox and that sandbox can't run docker container.
- So we had hours of discussion on creating Docker containers, and was actually using it back then????
- I think this deal with the workflow muddies the waters.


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

To try the tool, see [How to use the tool](#how-to-use-the-tool).

Current status:

- Built: task state changes, story and increment state, story acceptance, requirement coverage, product owner answers and questions, plan order, the next work answer, and gate lines.
- Built as a library: the state file `docs/PLAN_STATE.txt` and the status report `docs/PLAN_STATUS.md`.
- Built: the `planstatemachine` command line, with request IDs and HTTP-style exit status.
- Built: security findings and the import of an existing plan.
- Built: the guard hooks in `../.claude/hooks`, DD-013: the orchestrator and the planner may run only the release build of the tool, the architect only `help`, `version`, its read-only commands, `req status`, and `git show HEAD:<app>/docs/REQUIREMENTS.md`; agents edit only files inside the project, never the state file, the status report, `.claude`, `.git`, or `devtools/target`, and the business-analyst, the architect, and the planner only Markdown and text files under `<app>/docs`.
  - The guards work only when Claude Code registers the frontmatter hooks: trust the project folder, and leave `disableAllHooks` unset; `claude --debug` logs `Registered N frontmatter hook(s)` for each agent, see DD-013 for the other cases.
  - The agents run `target/release/planstatemachine`; build it with `cargo build --release` before a session.
- Built: the agent prompts that use the tool, and the `planstatemachine` skill in `../.claude/skills/planstatemachine/SKILL.md`, which tells every agent how to run the tool, quote values, and build request IDs.
  - The orchestrator records task states, answers, story acceptance results, and findings recorded for later, and routes the next work; the planner enters stories, tasks, and questions; the architect sets requirement status after the product owner approves at the requirement approval gate; the developer, the tester, and the reviewer run only read-only commands.
- Not built yet: the reviewer requirement review and the quality pass, and the move of `gui_editor/docs/PLAN.md` into the tool.

#### Repository map

- `Cargo.toml`: crate manifest, with the `planstatemachine` binary.
- `../.claude/hooks/`: the agent guard hooks, with their test script `tests/guards_test.sh`.
- `docs/`: charter, requirements, design decisions, state machine draft, and running notes.
- `scripts/`: the build, support, and release scripts of the repository, and the supply-chain policy files; see [Scripts](#scripts).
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

#### Scripts

`devtools/scripts` holds the build, support, and release scripts of every crate in the repository.
Each script runs from any directory unless the table says otherwise.
The shellcheck gate checks every script here (GEDT-AR-00055).

| File | Purpose |
|---|---|
| `.cargo/audit.toml` | `cargo audit` advisory exceptions, mirrored in both deny policy files. |
| `Containerfile` | Definition of the pinned tool image (GEDT-AR-00034). |
| `aws2xml_test_dump.sh` | Runs `aws2xml` against the current AWS account, then renders the dump with `sad2md`. |
| `build_aws2xml.sh` | Builds `aws2xml` with the host cargo; `--debug` for a debug build. |
| `build_gui_editor.sh` | Builds `gui_editor` in the tool image after the shellcheck gate and the supply-chain checks; `--debug` for a debug build. |
| `build_tui_editor.sh` | Builds `tui_editor` in a pinned Rust container after the supply-chain checks; `--debug` for a debug build. |
| `check_advisory_ignores.sh` | Fails when the advisory exception lists of `.cargo/audit.toml` and the deny policy files differ. |
| `check_dependencies.sh` | Runs `cargo audit` and `cargo deny` for `sad2md` and `sad_xml_sql` in the tool image. |
| `check_shellcheck.sh` | Shellcheck gate over the tracked scripts (GEDT-AR-00055, GEDT-AR-00056). |
| `check_version.sh` | Version rule check of `devtools` against a base ref (WFST-AR-00187); run from the repository root. |
| `deny-gui_editor.toml` | `cargo deny` policy of `gui_editor`. |
| `deny.toml` | `cargo deny` policy of `sad2md`, `sad_xml_sql`, and `tui_editor`. |
| `release_sad2md.sh` | Builds `sad2md` inside the release container; `release_sad2md_in_docker.sh` runs it. |
| `release_sad2md_in_docker.sh` | Builds `sad2md` in a Rust container and copies the binary to `$HOME/bin`. |
| `test_build_pipeline.sh` | Tests the build pipeline scripts against a fake container engine. |
| `tool_image.sh` | Builds, checks, and runs the tool image: `build`, or `run <dir> <command>`. |

Every container script refuses rootful docker (GEDT-AR-00061).

## Development environment

### Toolchain prerequisites setup

- Install Rust 1.89 or later with `rustup`; edition 2024 needs 1.85, and the directory lock of DD-008 needs 1.89.
- Install the `rustfmt` and `clippy` components: `rustup component add rustfmt clippy`.
- The crate has no dependencies, so the build needs no network access after the toolchain install.

### Local development loop

Build the tool with `cargo build` from the `devtools` directory.

Run the build checks in the pinned `gui_editor` tool image, from the repository root.
The dependency checks come first, so no `devtools` code compiles before they pass:

```bash
bash devtools/scripts/check_advisory_ignores.sh
bash devtools/scripts/tool_image.sh run devtools bash -c 'cd scripts && /usr/local/cargo/bin/cargo-audit audit --db /tmp/advisory-dbs/cargo-audit --deny warnings --file ../Cargo.lock'
bash devtools/scripts/tool_image.sh run devtools env ADVISORY_DB_DIR=/tmp/advisory-dbs /usr/local/cargo/bin/cargo-deny --locked --config scripts/deny.toml check --deny warnings
bash devtools/scripts/tool_image.sh run devtools cargo fmt --check
bash devtools/scripts/tool_image.sh run devtools cargo clippy --locked --all-targets -- -D warnings
bash devtools/scripts/tool_image.sh run devtools cargo test --locked
```

- `cargo audit` runs in `devtools/scripts`, because it reads `.cargo/audit.toml` from the working directory.
- Check the version rule with `bash devtools/scripts/check_version.sh <base ref>`: a change to `src` or `Cargo.toml` must raise the package version above the base branch.
- Run the guard hook tests on the host with `bash .claude/hooks/tests/guards_test.sh`, because the tool image has no `jq`.

### Test environment

- Unit tests sit in the `#[cfg(test)]` module of each file in `src/`.
- Integration tests in `tests/` use the public library API only.
- Each integration test name starts with the requirement ID it verifies, for example `wfst_fr_00022_refuses_new_dependency_on_retired_task`.
- The tests need no network and no environment variables.
- Each test that writes files works only in a private test directory and removes the directory at the end, [DD-015](docs/DESIGN.md#dd-015-private-test-directories).
  - `create_test_dir` in `tests/cli_support/mod.rs` creates the directory under the build temporary directory `target/tmp`, with a random name and owner-only access, and fails when the path exists.
  - `tests/test_directories.rs` checks the rules, WFST-TR-00153 to WFST-TR-00156.
  - One test starts the test binary again as a child process that holds the lock, then kills it, WFST-AR-00027.
  - The command line tests share helpers in `tests/cli_support/mod.rs`, and `tests/command_binary.rs` runs the built `planstatemachine` binary.
  - Some tests call `mkfifo` and `date`, because the standard library offers neither.
- A test marked `ignore` proves an open defect; run it with `cargo test -- --ignored`, and remove the marker when the defect is fixed.
- Each scenario test in `tests/scenarios.rs` is named `scenario_<id>_...` after its row in the scenario table of `docs/proposed_statemachine_draft.md`; `tests/scenario_table.rs` fails for each scenario with a tool command that no test names, [DD-020](docs/DESIGN.md#dd-020-scenario-table-checked-against-test-sources).

## Design decisions

See [DESIGN.md](docs/DESIGN.md).

## Development how to

### How to use the tool

The example takes one story with one task from an empty plan to done.
Run it from the `devtools` directory.
Lines starting with `#` show the main output; until the plan approval, every change prints the plan approval question.

```bash
cargo build
export PATH="$PWD/target/debug:$PATH"
APP=$(mktemp -d)        # the application directory
mkdir "$APP"/docs       # the tool needs an existing docs directory

planstatemachine req status --id Req-1 --status draft --request architect-r0 --by architect --app "$APP"
planstatemachine req status --id Req-1 --status approved --request architect-r1 --by architect --app "$APP"
planstatemachine story add --id Story-1 --increment MVP --request planner-r2 --by planner --app "$APP"
planstatemachine task add --id Task-1 --story Story-1 --kind story --increment MVP --covers Req-1 --request planner-r3 --by planner --app "$APP"
# Ask product owner: plan approval
planstatemachine answer record --item plan --agent orchestrator --question "Approve the plan?" --answer "Yes." --approves-plan --request planner-r4 --by planner --app "$APP"
# Hand off to developer: Task-1
planstatemachine task state --id Task-1 --to in-progress --request planner-r5 --by planner --app "$APP"
planstatemachine task state --id Task-1 --to verified --request planner-r6 --by planner --app "$APP"
# Hand off to tester: Task-1
planstatemachine task state --id Task-1 --to done --request planner-r7 --by planner --app "$APP"
# Story acceptance: Story-1
planstatemachine acceptance record --story Story-1 --result passed --request planner-r8 --by planner --app "$APP"
# Story done: Story-1
# Increment done: MVP
# Plan complete
cat "$APP"/docs/PLAN_STATUS.md
```

- The first change creates `docs/PLAN_STATE.txt` and `docs/PLAN_STATUS.md`; no init command is needed.
- An increment needs no definition: `MVP`, the first release step, exists as soon as the first story names it, and a task may only name an increment that a story names.
- Each change prints the next work, which tells the orchestrator what to do next.
- Running a change again with the same request ID prints the first output again and changes nothing.
- Callers build each request ID as `<caller>-r<revision>`; `planstatemachine revision --app "$APP"` prints the revision, which every accepted change raises by one.
- A requirement starts as `draft`; `req status` accepts only the status changes of WFST-FR-00204, and `superseded` and `retired` are final.
- The Requirement Coverage part of the status report lists, for each approved requirement, every task that covers the requirement with its task state, in plan order, for example `- Req-1: implemented, verified, covering tasks Task-1 done`; retired tasks are listed too, DD-016.
- A refused command changes nothing; for example, moving the done task back to `in-progress` prints `409 Conflict: task Task-1 cannot change from done to in-progress` and exits with status 4.
- `planstatemachine help` lists every command with its flags, and `planstatemachine help task state` shows one command.

### How to read the command line output

Every command names the application with `--app`.
A command that changes the state also needs a request ID with `--request`; repeating the same command with the same request ID changes nothing and prints the first output again.
A command that changes the state also names its caller with `--by`: `orchestrator`, `planner`, or `architect`; any other caller is refused with `403 Forbidden`.
Run `planstatemachine version` for the version.
The full command and flag list is DD-011 in [DESIGN.md](docs/DESIGN.md).

Each output item is one `key: value` line; fields of one item are separated by tabs.
The exit status follows the HTTP status class:

- `0`: done.
- `2`: the state was saved, but the status report was not updated; standard error starts with `202 Accepted:`.
- `4`: refused, with the state unchanged; standard error starts with the status, for example `409 Conflict:`.
- `5`: system error; standard error starts with `500 Internal Server Error:`.

### How to run the tests of one requirement

Pass the requirement ID in lower case as a filter: `cargo test wfst_fr_00026`.

Cargo runs every test whose name contains the filter, in all test files.
Run the tests of one file with `cargo test --test story_state`.

### How to move an existing plan into the tool

The `import` command fills an empty plan from an import file.
The import file uses the record format of `docs/PLAN_STATE.txt`, see DD-001 in [DESIGN.md](docs/DESIGN.md), with two reliefs: the fields of a record may come in any order, and empty fields may be left out.
Each task gives its current state directly, for example `state=done` or `state=waiting` with `wait=<reason>`.

```bash
{
  printf 'planstatemachine-state 1\n'
  printf 'increment\tid=MVP\n'
  printf 'requirement\tid=FEAT-AR-00001\tstatus=draft\n'
  printf 'story\tid=Story-1\tincrement=MVP\tplacement=active\tacceptance=pending\tfailed=0\n'
  printf 'task\tid=Task-1\tstory=Story-1\tkind=story\tincrement=MVP\tstate=done\n'
  printf 'task\tid=Task-2\tstory=Story-1\tkind=story\tincrement=MVP\tdepends=Task-1\tstate=waiting\twait=Upstream release\n'
  printf 'answer\tdate=2026-11-20\tagent=planner\titem=plan\tapproves=no\tquestion=Approve the plan?\ttext=Yes.\n'
} > plan_import.txt
planstatemachine import --file plan_import.txt --request planner-r0 --by planner --app "$APP"
```

- Fields are separated by tab characters; `printf` writes them as `\t`, because a copy-paste of a literal tab often turns it into spaces, and the import is then refused at line 2.
- The tool refuses an import into a plan that already has records, and every check of the state file applies, with the line number of the problem.
- The tool writes the state file in its exact form, and the import file stays unchanged.
- Requirements come in as `draft` and a recorded plan approval as `approves=no`; the product owner approves both again after the import.
- An import raises no `Story done` or `Increment done` gate lines, because it brings in finished work without finishing it now.

### How to see the refusal messages

A refused command writes its message to standard error, after the HTTP-style status.
To see one, run this after the example in [How to use the tool](#how-to-use-the-tool):
`planstatemachine task state --id Task-1 --to in-progress --request planner-r8 --by planner --app "$APP"`.
The task is done, so the tool prints `409 Conflict: task Task-1 cannot change from done to in-progress` and exits with status 4.

## Development troubleshooting

- `edition 2024 is unstable` or `feature edition2024 is required`: the toolchain is older than Rust 1.85; run `rustup update`.
- `use of unstable library feature` for `File::lock`: the toolchain is older than Rust 1.89; run `rustup update`.
- `cargo clippy` fails with a dead code error after you remove a test: delete the test helper that only the removed test used.
