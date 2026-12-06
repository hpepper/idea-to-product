---
name: planstatemachine
description: Run the workflow state tool `planstatemachine`, which keeps the plan state of an application: task and story states, requirement status, product owner answers and questions, and security findings. Use when reading or changing the plan state, building a request ID, quoting command values, or reading the tool output and exit status.
---

# Workflow state tool

The tool keeps the workflow state of one application in `<app>/docs/PLAN_STATE.txt` and writes the status report `<app>/docs/PLAN_STATUS.md` after every change.
Only the tool writes either file; never edit them.
The tool refuses every change the state machine does not allow, so a refusal is an answer, never something to work around.
The design is in `devtools/docs/DESIGN.md`, and `devtools/README.md` has a worked example.

## Running the tool

- Run the binary by its absolute path: `<project>/devtools/target/release/planstatemachine`, where `<project>` is the absolute path of the repository root, the working directory of the session.
- When the binary is missing, write `Blocked` with the reason "the planstatemachine release build is missing; run `cargo build --release` in devtools".
- Name the application with `--app <app>`, as a relative directory such as `gui_editor`.
- Run exactly one tool command per Bash request, with nothing else: no `cd`, no variables, no pipes, no redirection, no `&&` or `;`.
- `planstatemachine help` lists every command with its flags.
  `planstatemachine help task state` shows one command, but the guard allows only the plain `help`.

## Quoting values

A guard hook checks every Bash request of the orchestrator, the planner, and the architect, and blocks anything a shell could expand.
The same rules keep the commands of every other agent safe.

- Write a value as a plain word when it holds only letters, digits, and `_ . / : , + @ % -`, for example `--id Task-12`.
- Put every other value in single quotes, for example `--reason 'Waits for the product owner'`.
  - Inside single quotes, every character is literal, line feeds included.
  - Write an apostrophe as `'\''`, for example `--answer 'It'\''s fine.'`.
  - A value holding `=` is always quoted, for example `--text 'a=b'`.
- Never use `"`, `$`, backquotes, `*`, `?`, `~`, `#`, `!`, a tab, or a line feed outside single quotes.
- Copy the answer of the product owner verbatim into `--answer`, line feeds included.

## Reading the output

- Exit status 0: done; standard output holds one `key: value` item per line, and the fields of one item are separated by tabs.
- Exit status 2: the change was saved, but the status report was not updated; the change counts as done, and report the warning on standard error.
- Exit status 4: refused, the state is unchanged; the first line of standard error holds the status and the reason, for example `409 Conflict: task Task-1 cannot change from done to in-progress`.
  A read command on an item that does not exist also exits 4, with `404 Not Found`; that answer means the item is not entered yet.
- Exit status 5: a system error; write `Blocked` with the message.
- Every accepted change prints the gate lines `Story done: <story>` and `Increment done: <increment>`, if any, then the next work answer.
  `next` prints the next work answer alone.

The next work answer is one of:

- `Ask product owner: pending questions`, then one `Question:` line per pending question, with its `item`, `text`, `option` fields, and `default`.
- `Ask product owner: plan approval`, then the plan approval question.
- `Ask product owner: failed acceptance`, then the question for a story that failed acceptance three times.
- `Story acceptance: <story>`, then one `Re-check: <requirement>` line per re-check requirement.
- `Hand off to developer: <task>`, for a planned or in progress task.
- `Hand off to tester: <task>`, for a verified task, which needs a fresh test report.
- `Plan waiting`, then one `Blocked task:` or `Blocked story:` line per blocked item, with its wait reason or the dependencies it waits for.
- `Plan complete`.

## Changing the state

Only the orchestrator, the planner, and the architect change the state, each only with the commands its prompt names, which the guard enforces; the developer, the tester, and the reviewer only run the read-only commands `task show`, `story show`, `answer find`, and `finding find`.

- Every changing command takes `--by <your agent name>` and `--request <request ID>`.
- Build the request ID from the plan revision: run `revision` just before the change, and use `<your agent name>-r<revision>`, for example `planner-r7`.
  Every accepted change raises the revision by one, so read it again before the next change.
- A repeated command with the same request ID changes nothing and prints the output of the first run.
- `409 Conflict: request ID ... was already used for a different command`: another change came first; read the revision again and send the change with the new ID.
- After an interruption, a restart, or a lost answer, check first whether your change already landed, with `task show`, `story show`, `answer find`, or `finding find`, and send it only when it is missing.
  A new request ID would apply the change a second time.

## Commands by purpose

| Purpose | Commands |
| --- | --- |
| Answers | `answer record`, `answer find --item <ID>` |
| Help | `help`, `version` |
| Migration | `import` |
| Next work | `next`, `revision`, `report` |
| Plan items | `story add`, `story defer`, `story retire`, `story bring-back`, `story reopen`, `task add`, `task update`, `task show`, `story show` |
| Questions | `question add`, `question list` |
| Requirements | `req status` |
| Security findings | `finding record`, `finding find`, `finding close`, `finding reopen`, `finding list` |
| Story acceptance | `acceptance record` |
| Task state | `task state` |

- An item key is a task, story, or requirement ID, or `plan` for the plan approval.
- A security finding location is a file plus a function or section name, for example `gui_editor/src/io.rs, fn load_project`, never a line number, so a finding stays the same after an edit moves its line.
- Before reporting a security finding, run `finding find` with its location and text; a recorded finding is not reported again.
- Only the orchestrator closes or reopens a finding, and only on a recorded product owner answer about that finding (WFST-AR-00212).
- Before raising a question or a change request, run `answer find` for the item; an answer is binding for the item it answers.
