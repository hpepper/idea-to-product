# Workflow State Tool Requirements Running Notes

## Introduction

### Purpose

Working notes about [REQUIREMENTS.md](REQUIREMENTS.md) from test and review passes.

### References

- [REQUIREMENTS.md](REQUIREMENTS.md): requirements of the workflow state tool.
- [DESIGN.md](DESIGN.md): design decisions of the workflow state tool.

## Test Pass of the Data Model and Task State Transitions

- Date: 2026-11-27.
- Scope: WFST-FR-00010 to WFST-FR-00021, WFST-FR-00050 to WFST-FR-00052, WFST-AR-00031, and the in-memory part of WFST-AR-00013.
- Tests: `tests/task_state.rs`, `tests/requirement_status.rs`, `tests/arguments_as_data.rs`.
- The plan API offers no operation that sets changed files or open findings of a task, so that part of WFST-FR-00010 has no test yet.
- WFST-FR-00018 does not say whether a new task may depend on a task that is already retired; the library accepts such a dependency, and the dependent task can never start.
- WFST-FR-00052 states no rule for the replacement: the library refuses an unknown or unapproved replacement, and accepts a requirement that replaces itself.
- Resolved on 2026-11-27 by the product owner: WFST-FR-00022 refuses a dependency on a retired task, and WFST-FR-00055 and WFST-FR-00056 set the replacement rule.
- Fixed on 2026-11-27: the text type of DD-006 accepted Unicode format and separator characters, for example U+2028 and U+202E; the text type now refuses the Cf, Zl, and Zp categories.

## Follow-up Test Pass of the New Requirements

- Date: 2026-11-27.
- Scope: WFST-FR-00022 to WFST-FR-00024, WFST-FR-00031, WFST-FR-00054 to WFST-FR-00057, WFST-FR-00070 to WFST-FR-00073, and WFST-AR-00033 to WFST-AR-00036.
- The plan API offers no operation that retires a story, so WFST-FR-00024 and the retired part of WFST-FR-00031 have no test yet.
- The plan API still offers no operation that sets changed files or open findings of a task.

## Story, Increment, and Coverage Derivation Changes

- Date: 2026-11-29.
- Source: product owner decisions 1 to 4 of 2026-11-29.
- Superseded: WFST-FR-00010 by WFST-FR-00009, WFST-FR-00030 by WFST-FR-00032, WFST-FR-00053 by WFST-FR-00045 to WFST-FR-00047.
- New: WFST-FR-00033, WFST-FR-00034, WFST-FR-00074, WFST-FR-00080 to WFST-FR-00094.
- Gaps closed on 2026-11-29 under Change-request-3 of 2026-11-27, from the checks the code makes:
  - Re-check requirement IDs: WFST-FR-00083 amended to replace the stored IDs; WFST-FR-00074, WFST-FR-00089, and WFST-FR-00090 added.
  - Moving a story out of the deferred list: WFST-FR-00091 added.
  - Acceptance results: WFST-FR-00092 to WFST-FR-00094 added.
  - Increments are not stored items, so the tool does not check that a named increment exists; see Increment in the vocabulary.
- Intended: a deferred story whose tasks are all retired derives as ready for acceptance as soon as it is brought back, through WFST-FR-00027 and WFST-FR-00088; the planner adds tasks next.
- The Requirement states section and scenario g of the state machine draft were updated to match the decisions.
- Confirmed on 2026-11-29 by the product owner: WFST-FR-00074, WFST-FR-00083, and WFST-FR-00089 to WFST-FR-00094 as written, except WFST-FR-00091.
- WFST-FR-00091 reworded in place on 2026-11-29 at the product owner's request, with this meaning: "The tool shall refuse to bring back a story that is not deferred."
- Decided on 2026-11-29 by the product owner: work from a retired story no longer counts toward requirement coverage; coverage ignores tasks whose story is retired, as well as retired tasks.
  - WFST-FR-00045 and WFST-FR-00046 changed in place through the new vocabulary term counted task; WFST-FR-00047 follows through WFST-FR-00045 and was reworded only to name the requirement.
- WFST-FR-00086 to WFST-FR-00088 reworded in place to use the same term, bring back, which the vocabulary now defines; the meaning is unchanged.

## Test Pass of Story State, Increment State, Acceptance, and Coverage

- Date: 2026-11-29.
- Scope: WFST-FR-00009, WFST-FR-00024 to WFST-FR-00029, WFST-FR-00031 to WFST-FR-00034, WFST-FR-00045 to WFST-FR-00047, WFST-FR-00074, and WFST-FR-00080 to WFST-FR-00094.
- Tests: `tests/story_state.rs`, `tests/requirement_coverage.rs`; `tests/task_state.rs` now cites WFST-FR-00009 instead of the superseded WFST-FR-00010.
- The plan API offers no operation that sets story waivers, so that part of WFST-FR-00025 has no test yet.
- The plan API offers no query for the stories that map to a requirement; WFST-FR-00045 is tested through the verified coverage flag.
- The bring back operation takes a required increment, so the refusal of WFST-FR-00086 belongs to the command line, which is not built yet.

## Next Work, Gate Lines, Answers, and Questions

- Date: 2026-11-29.
- Source: product owner acceptance on 2026-11-29 of the architect recommendations 1 to 11 of the gap check, and item 12, the draft passages.
- Decisions as accepted:
  - 1: each pending question has a question ID and an item key; an answer that settles a question names its ID, and an unknown ID is refused.
  - 2: plan approval is an answer with the fixed item key `plan`.
  - 3: a recorded plan approval stays; a re-plan asks for approval only through a normal pending question.
  - 4: `Hand off to tester` for a verified task, `Hand off to developer` for a planned or in progress task.
  - 5: a story ready for acceptance with a story dependency that is not done gives `Plan waiting`; `Plan complete` only when every story is done, retired, or deferred.
  - 6: retiring a story removes it from the story dependencies of other stories.
  - 7: a deferred story dependency blocks, and `Plan waiting` names it.
  - 8: gate lines come from the states before and after the command; no `Increment done` for an increment whose stories are all retired.
  - 9: `Ask product owner` carries every pending question with its ID, options, and default; the plan approval question has a fixed wording.
- Decisions as accepted, continued:
  - 10: from the third failed acceptance pass, `Ask product owner` for that story; a recorded answer about the story resets the count.
  - 11: plan order is increment order, then the order in which items were added.
- Superseded: WFST-FR-00035 by WFST-FR-00100 to WFST-FR-00102, WFST-FR-00036 by WFST-FR-00108 and WFST-FR-00109, WFST-FR-00037 by WFST-FR-00111, WFST-FR-00038 by WFST-FR-00112, WFST-FR-00040 by WFST-FR-00125, WFST-FR-00042 by WFST-FR-00120 and WFST-FR-00122.
- New: WFST-FR-00095 to WFST-FR-00097, WFST-FR-00103 to WFST-FR-00107, WFST-FR-00110, WFST-FR-00114 to WFST-FR-00116, WFST-FR-00121, WFST-FR-00123, WFST-FR-00124, WFST-FR-00126 to WFST-FR-00129.
- WFST-FR-00113 is not used.
- Architect choices that the decisions imply, confirmed on 2026-11-29 by the product owner as written, except the last one:
  - The approval marker of WFST-FR-00126 and WFST-FR-00127 tells an approval from a rejection, because the tool cannot read the verbatim answer.
  - WFST-FR-00121 also refuses a question ID that a recorded answer already names, so an answer never points at two questions.
  - WFST-FR-00124 refuses an answer whose item key differs from its question, so an answer cannot settle the wrong item.
  - WFST-FR-00128 refuses `plan` as a story, task, or requirement ID, so the approval key never collides with an item.
  - Defaults of the fixed questions: approve in WFST-FR-00104, continue in WFST-FR-00105.
  - WFST-FR-00106 adds the re-check requirement IDs to `Story acceptance`, because the acceptance pass tests them again.
  - Changed on 2026-11-29 by the product owner: the tool refuses a new task whose increment no story names, WFST-FR-00117, instead of placing such a task last; WFST-FR-00116 edited in place to drop that clause.
- Decided on 2026-11-29 by the product owner: the answer text of a product owner answer, and only that field, may contain plain line breaks, U+000A; every other character rule of WFST-AR-00034 still applies to it, including the refusal of U+000D and other control characters.
  - WFST-AR-00034 edited in place, because it is not committed, to point at the new exception WFST-AR-00037.
  - WFST-AR-00038 first showed the answer as a quoted block in the status report.
  - Replaced on 2026-11-29 by the product owner: the status report shows each answer on one line, with the escape markers of the state file, so that every file the tool writes can be processed line by line; WFST-AR-00038 changed in place, because it is not committed.
  - The state file stores the line breaks escaped, as DD-001 already escapes newlines; no new requirement.
- Decided on 2026-11-29 by the product owner, from the reviewer's item key change request: story, task, and requirement IDs are unique across the three kinds.
  - WFST-FR-00075 refuses a new item whose ID another kind already uses, and WFST-FR-00076 names that item in the refusal.
  - The duplicate refusals within one kind stay, now under WFST-FR-00077 for stories and WFST-FR-00078 for tasks, per Change-request-3.
  - A requirement ID that already exists updates the status instead, WFST-FR-00079, so no duplicate refusal applies to requirements.
- At the product owner's request, example and test IDs now use readable prefixes: `Story-1`, `Task-1`, `Req-1`, `Inc-1`, and `Q-1`.
- Code impact: `increments` in `src/derive.rs` orders increments by the current first story, while WFST-FR-00114 needs the first time any story named the increment, so the order must be stored.
  - Resolved on 2026-11-29: the plan stores the increment order, and `increments` follows it.

## Test Pass of Next Work, Gate Lines, Answers, and Questions

- Date: 2026-11-29.
- Scope: WFST-FR-00041, WFST-FR-00095 to WFST-FR-00097, WFST-FR-00100 to WFST-FR-00112, WFST-FR-00114 to WFST-FR-00117, WFST-FR-00120 to WFST-FR-00129, and a re-check of WFST-FR-00045 to WFST-FR-00047.
- Tests: `tests/next_work.rs` and `tests/answers.rs`; no defect found.
- The command layer is not built, so the gate lines are tested through `gate_lines` on the plans before and after an operation.
- The fixed question data of WFST-FR-00104 and WFST-FR-00105 sits in constants of `src/next.rs`, not in the `NextWork` value; the output test belongs to the command line work item.

## Carried Forward to the Persistence Work Item

- Recorded on 2026-11-29 from the work item 3 review: answer text may now hold line feeds, WFST-AR-00037.
  - The state file writes one record per line, so the writer must escape answer text exactly as DD-001 states, or an answer could inject records into `PLAN_STATE.txt`.
  - The persistence work item needs a round-trip test with an answer that holds a line feed, a literal backslash followed by `n`, a backslash followed by `t`, a comma, and `key=value` text.

## Persistence Requirements

- Date: 2026-11-29.
- Every requirement before this pass is committed, so none was changed; all IDs below are new.
- Request IDs, WFST-FR-00001 and WFST-FR-00002, move to the command line work item.
- Product owner decisions of 2026-11-29:
  - 1: a missing state file is an empty plan; the first accepted change creates the file; read-only commands work on the empty plan; WFST-AR-00016 to WFST-AR-00018.
  - 2: a state file that cannot be read is refused for every command, with no automatic repair, and the message names the line number and the problem; WFST-AR-00019, WFST-AR-00021 to WFST-AR-00023.
  - 3: the status report content and its order; WFST-AR-00024, with the item order within each part in WFST-AR-00025.
- Design choices of the main session, recorded as decisions in DESIGN.md, with requirements per Change-request-3:
  - 4: symbolic links refused, DD-009, WFST-AR-00039.
  - 5: commands serialized by an exclusive lock on the `docs` directory, DD-008, WFST-AR-00026 and WFST-AR-00027.
  - 6: items stored in the order added, increments in the order first named, plan approval derived from the answers; DD-001 corrected; WFST-AR-00028 and WFST-AR-00029.
  - 7: byte-identical round trip, WFST-AR-00040.
- Architect choices, confirmed on 2026-11-29 by the product owner:
  - WFST-AR-00022 turns the open list of decision 2, "such as", into a closed list; it adds a task of an unknown story, a story dependency on an unknown story, a waiting task without a wait reason, and a superseded requirement without a replacement ID, which mirror the existing command rules.
  - WFST-AR-00025 lists requirements in ID order in the status report.
- Gaps, closed on 2026-11-29:
  - Missing `docs` directory, by the product owner: refused, the message names the path, and nothing is created; WFST-AR-00042 and WFST-AR-00043.
  - Symbolic links, by the main session: WFST-AR-00039 also refuses a status report that is a link; the application directory may be a link, because the caller names it; DD-009.
  - Lock time limit, by the product owner: none; DD-008 records why.
  - Consistency of answers, questions, and every other check the reader in `src/store.rs` makes, by the main session: WFST-AR-00041, and the format checks added to WFST-AR-00019.
- Lock scope corrected on 2026-11-29 by the main session: only commands that change the state take the lock, because every write replaces both files by rename; WFST-AR-00026 and DD-008 changed in place.
- Added on 2026-11-30 from the persistence test pass, under the product owner's broken file decision and Change-request-3, after commit 317e3ae, as siblings because the existing IDs are committed:
  - WFST-AR-00044 and WFST-AR-00045: the reader accepts only the exact form the writer produces, for example fields in the fixed order and numbers without a sign or a leading zero, and names the first differing line.
  - WFST-AR-00046: symbolic links are refused when the workspace opens, before any read or write; DD-009 adjusted.
- Change-request-escaping, product owner decision of 2026-11-30, from the persistence review: free text in the status report escapes `<`, `>`, and `&` as entities, and `[`, `]`, and backtick with a backslash, after the escaping of WFST-AR-00038, so that a Markdown viewer shows the text as typed and no text hides or links parts of the report; WFST-AR-00047 sits beside WFST-AR-00038.
  - WFST-AR-00047 edited in place on 2026-11-30: the backslash and line feed escaping of WFST-AR-00038 applies first to every field it lists, so that typed text such as `\[` shows as typed.
- Change-request-cycles, main session decision of 2026-11-30 under the broken file decision and Change-request-3: the reader refuses a task dependency cycle and a story dependency cycle, which no command can create; WFST-AR-00048 extends the list of WFST-AR-00041.
  - A replacement ID whose requirement is no longer approved is a valid state, because the replacement can be superseded or retired later, so the reader does not check it.
- Commit check on 2026-11-30: WFST-AR-00044 to WFST-AR-00048 do not appear at git `HEAD`, so they are still uncommitted.
- Resolved on 2026-11-29 by the main session: DD-001 now follows the record type order of `src/store.rs`: increments, requirements, stories, tasks, questions, answers.

## Test Pass of Persistence

- Date: 2026-11-29.
- Scope: WFST-AR-00010 to WFST-AR-00019, WFST-AR-00021 to WFST-AR-00029, WFST-AR-00038 to WFST-AR-00043, and the persistence part of WFST-AR-00030.
- Tests: `tests/persistence.rs` and `tests/status_report.rs`; the security review round trip with a hostile answer text passes.
- Defects found, each with an ignored test that fails:
  - Defect-1: `Workspace::save` writes the state file before it refuses a linked status report, so a refused command changes the state file; WFST-AR-00013 and WFST-AR-00039.
  - Defect-2: a read through `Workspace::for_reading` loads the state while the status report is a symbolic link; WFST-AR-00039.
  - Defect-3: the reader accepts fields in any order and numbers with a plus sign or a leading zero, and such a file does not write back byte-identical; WFST-AR-00040.
- Not testable in process: a power loss or a kill during the write of WFST-AR-00012; the tests cover a stale temporary file, a failed write, and readers during repeated saves.

## Persistence Review Fixes

- Fixed on 2026-11-30: Defect-1 to Defect-3 from the persistence test pass; the defect tests run as regression tests, without the ignore marker.
- Fixed on 2026-11-30 from the persistence review:
  - Blocker-1: `save` writes and syncs both temporary files before the first rename, so a failure before that rename leaves both files unchanged.
  - Major-1: `save` refuses a `docs` path that no longer names the locked directory.
  - Major-3: a state file or status report that is not a regular file is refused, so a FIFO cannot block a command that holds the lock.
  - Minor-1: a state file that is not valid UTF-8 is refused with the line number.
  - Nit-3: a replaced file keeps its permissions.
- Accepted risk, recorded in DD-009: a `docs` directory swapped between the last check and a rename is not detected, because the standard library has no rename relative to a directory handle.

## Test Pass of Persistence Review Fixes

- Date: 2026-11-30.
- Scope: WFST-AR-00044 to WFST-AR-00048, and the review fixes Blocker-1, Major-1, Major-3, Minor-1, and Nit-3 under WFST-AR-00012, WFST-AR-00013, WFST-AR-00023, and WFST-AR-00030.
- Defect-1 to Defect-3 are fixed; their tests run as regression tests.
- No defect found.
- Not tested: `StateSavedReportFailed`, because no failure after the state rename can be caused in process without a race.
- Observation: a failed report staging left `.PLAN_STATE.txt.tmp` behind until the next save removed it; no requirement covers it.
  - Fixed on 2026-11-30: `save` removes the staged files when it fails before the state rename, and the Blocker-1 test checks that the staged state file is gone.

## Command Line Requirements

- Date: 2026-11-30.
- Out of scope: findings, WFST-FR-00043 and WFST-FR-00044, and migration, WFST-FR-00060 and WFST-FR-00061; later work items.
- Product owner decisions of 2026-11-30:
  - 1: syntax with named flags and repeated list flags; WFST-AR-00054 to WFST-AR-00058; flags in DD-011.
  - 2: read-only and changing command sets; WFST-AR-00059 to WFST-AR-00061, WFST-FR-00130, WFST-FR-00132 to WFST-FR-00134.
  - 3: `key: value` output, gate lines then next work, one line per pending question, escaped free text; WFST-AR-00062 to WFST-AR-00065.
  - 4: answers stamped with the UTC date; WFST-FR-00131; a caller-given date is an unknown flag, WFST-AR-00056.
  - 5: exit status 0, 2, 4, and 5 with an HTTP-style status line; WFST-AR-00006 to WFST-AR-00009 replace WFST-AR-00003; WFST-AR-00050 to WFST-AR-00053; mapping in DD-010.
  - 6: request log with the normalized command and first output; WFST-FR-00003 and WFST-FR-00004 replace WFST-FR-00001; WFST-FR-00005, WFST-FR-00006, WFST-AR-00049, WFST-AR-00067; request records last in DD-001.
- Architect choices: 403 for a symbolic link and 202 for exit status 2 in DD-010; refusal of a request ID on a read-only command, WFST-AR-00061; flag names in DD-011; `--result` for the acceptance result, because every value is a named flag.
- Gaps accepted on 2026-11-30 by the product owner as recommended:
  - 1: a repeat of an applied request rewrites the status report; WFST-FR-00007.
  - 2: request matching stays strict by flag order; DD-003.
  - 3: `task state` sets changed files with summaries and open findings; WFST-FR-00135 to WFST-FR-00138; accepted on every target state, DD-011.
  - 4: a question needs an option, and its default must be one of them; WFST-FR-00139 and WFST-FR-00140.
  - 5: the request log grows by one record per change; accepted, no removal.
  - 6: WFST-AR-00068 and WFST-AR-00069 for Major-3 and Minor-1.
- No command cleared the open findings of a task, because a repeated flag cannot give an empty list.
  - Decided on 2026-11-30 by the product owner: `task state` gets a `--clear-findings` switch, refused together with `--finding` with status 400; WFST-FR-00141 and WFST-FR-00142, DD-011.
- Aligned on 2026-11-30 with the code and the README, from the command line test pass:
  - Change-request-1: DD-011 follows `command_flags` in `src/cli.rs` and is Accepted, because the product owner accepted the plan on 2026-11-30.
  - Change-request-2: WFST-AR-00051 maps 403 also to a file that is not a regular file and to a replaced `docs` directory; WFST-AR-00070 gives the replaced `docs` check its own ID, Change-request-3; a task increment that no story names is 404.
  - Change-request-3: WFST-AR-00062 exempts the bare signals `Plan waiting` and `Plan complete` and the Markdown output of `report`.
  - The normalized command is built from the parsed flags: the command words, then each flag in the order given with its value, without `--app`; `--request` stays in.
  - Defect-4 to Defect-7 from the command line test pass are fixed.
- From the command line review on 2026-11-30, under Change-request-3:
  - WFST-AR-00073 refuses an empty `--app` value with 400, because an empty path names the current directory, so a caller passing an unset variable would change an unrelated application.
  - Product owner request of 2026-11-30: `version` and `help` commands; WFST-AR-00074 replaces the committed WFST-AR-00002, because neither command takes an application directory; WFST-AR-00075 to WFST-AR-00080; WFST-AR-00062 edited in place to exempt the help text; DD-011.
  - Product owner decision of 2026-11-30: WFST-AR-00081 replaces the committed WFST-AR-00020; only scenarios that use a tool command need an automated test of those commands.
    - The scenario table of the state machine draft has a Tool commands column; scenarios u, v, y2, z2, z3, z6, and z7 hold none and are tested in the agent integration work item; n and r wait for the migration and findings work items.
    - Corrected on 2026-11-30: z4 and z5 change a requirement status, so they use `req status`; z4 goes approved, draft, approved, and z5 returns a rejected change from draft to approved or discards a new draft that is never planned.
  - Product owner decision of 2026-11-30: a `task update` command for re-plan scenarios d, p, z10, and z11; WFST-AR-00082 replaces the committed WFST-AR-00060; WFST-FR-00143 to WFST-FR-00151; DD-011.
    - Product owner decision of 2026-11-30, from finding Finding-1 of the scenario test pass, scenarios c and i1: `task update` also takes `--changed-file` with `--summary`, `--finding`, and `--clear-findings`, with the rules of `task state`; WFST-FR-00152; WFST-FR-00147 edited in place, because an update with only task work is valid; a done or retired task still cannot be updated, WFST-FR-00148.
    - Defect-10 fixed on 2026-11-30: a task that depends on itself is a dependency cycle, WFST-FR-00150, refused with 409.
    - Architect choices: an empty list is given by `--clear-depends`, `--clear-done-when`, and `--clear-covers`, as with `--clear-findings`; an update that names no list is refused, WFST-FR-00147.
  - WFST-AR-00036 is committed, so WFST-AR-00071 and WFST-AR-00072 replace it: refusal messages show a path in full, escaped by WFST-AR-00035; a cut path is hard to act on, and a Linux path is at most 4096 bytes.
- Gaps raised to the product owner on 2026-11-30, before the answers above:
  - Replay of a request whose first run exited 2: the stored output is printed, but nothing rewrites the stale status report until the next change.
  - A retry with the same flags in another order is refused as a request ID clash, because the normalized command keeps the order.
  - No command sets the changed files, summaries, or open findings of WFST-FR-00009.
  - `question add` has no rule that the default is one of the options, and no minimum number of options.
  - The request log grows by one record per change, with no removal.
  - The review fixes Major-3, a state file or status report that is not a regular file, and Minor-1, a state file that is not valid UTF-8, are checks without a requirement ID, Change-request-3.

## Test Pass of the Command Line

- Date: 2026-11-30.
- Scope: WFST-AR-00004 to WFST-AR-00009, WFST-AR-00049 to WFST-AR-00065, WFST-AR-00067 to WFST-AR-00069, WFST-FR-00002 to WFST-FR-00007, the command-line part of WFST-FR-00086, WFST-FR-00130 to WFST-FR-00142, and the command-level parts of WFST-AR-00013, WFST-AR-00014, and WFST-AR-00018.
- Tests: `tests/command_line.rs`, `tests/command_replay.rs`, and `tests/command_binary.rs`, with helpers in `tests/cli_support/mod.rs`.
- Exit status 2 is caused in process: the test holds the lock while it takes the read permission of `docs`, so only the final directory sync fails.
- Defects found, each with an ignored test that fails:
  - Defect-4: the normalized command drops any argument equal to `--app` or `--request` together with the next argument, even when it is a flag value, so two different commands share one normalized command and replay each other; WFST-FR-00004 and WFST-AR-00049.
  - Defect-5: the application path goes into refusal messages unescaped, so a line feed in `--app` adds a line to standard error; WFST-AR-00050 and WFST-AR-00035.
  - Defect-6: a new task whose increment no story names gives 409, while DD-010 and WFST-AR-00051 give 404 for a named item that does not exist.
  - Defect-7: the normalized command also drops `--request` and its value, while the vocabulary drops only `--app`.
- Conflicts between DD-011 and the code, raised to the architect: flag names, and `--done-when` required in DD-011 but optional in the code.
- Requirement questions raised to the architect: the status code of WFST-AR-00068 and of a replaced `docs` directory, and whether the bare signal lines of WFST-FR-00110 and the Markdown output of WFST-FR-00130 meet WFST-AR-00062.

## Command Line Review Fixes

- Fixed on 2026-11-30 from the command line review:
  - Code-finding-1: an empty `--app` is refused with 400, because an empty path would name the current directory.
  - Code-finding-3 and Code-finding-4: comments on the request record and on output items corrected.
  - Test-finding-1: the exit 2 test waits for the command to hold its own handle on `docs`, read from `/proc/self/fd`, instead of a fixed pause.
  - Deferred-1: the README example uses `mktemp -d`.
- Kept on 2026-11-30, Code-finding-2: refusal messages repeat a path in full, escaped but not cut at 64 characters, because a cut path is hard to act on and a Linux path is at most 4096 bytes.
- Note on Test-finding-2: as root, the permission-based tests for WFST-AR-00007, WFST-AR-00009, WFST-AR-00052, and WFST-AR-00053 skip themselves, so these IDs are verified only by a run as a normal user.

## Test Pass of Help and Version

- Date: 2026-11-30.
- Scope: WFST-AR-00062 as changed, and WFST-AR-00074 to WFST-AR-00080; tests in `tests/command_help.rs`.
- WFST-AR-00080 is tested from the help text itself: each listed command runs with its listed flags without an unknown command or flag refusal, every other word pair is refused as an unknown command, and every flag outside the line of a command is refused.
- Defects found, each with an ignored test that fails:
  - Defect-8: the help text lists `help` and `version` as commands, but `help help` and `help version` are refused with 404; WFST-AR-00077 and WFST-AR-00078.
  - Defect-9: the tool accepts `--help`, `-h`, and `--version` given alone, but the help text does not list them; WFST-AR-00080.

## Test Pass of Task Update and Scenarios

- Date: 2026-11-30.
- Scope: WFST-FR-00143 to WFST-FR-00151 and WFST-AR-00082 in `tests/task_update.rs`; WFST-AR-00081 in `tests/scenarios.rs`, one test per scenario with tool commands.
- Scenarios without a test: n and r, later work items; u, v, y2, z2, z3, z6, and z7, agent integration.
- Defect Defect-10, with an ignored test that fails: a task update with a dependency on itself is refused with 404 and the message that the task is not a task of this application; DD-010 and WFST-AR-00051 give 409 for a dependency rule.
- Finding Finding-1, for the architect: scenario c keeps a task in progress after a tester defect, and scenario i1 restarts the developer with the open findings, but no command records open findings without a state change, because `task state` refuses a change from in progress to in progress.
- Follow-up on 2026-11-30: Defect-10 is fixed and its test runs as a regression test; Finding-1 is resolved by `task update` task work, WFST-FR-00152.
  - Scenario c records the tester defect with `task update --finding` while the task stays in progress; scenario i1 shows findings from a reviewer round and a tester round.
  - Task work on `task update` is tested under WFST-FR-00152 and WFST-FR-00147; the tests that need the changed WFST-FR-00147 text use the current ID until the architect changes it.

## Security Findings Requirements

- Date: 2026-12-01.
- Every earlier requirement is committed, so changed IDs are superseded.
- Product owner decisions of 2026-11-30:
  - 1: the same finding has exactly the same location and finding text, closed findings included; a reworded text is a new finding; WFST-FR-00161 and WFST-FR-00162 replace WFST-FR-00044.
  - 2: the tool numbers findings `Finding-1`, `Finding-2`, and prints the ID; a replay returns the same ID through the request log; WFST-FR-00163 and WFST-FR-00164.
  - 3: a finding is attached to a task or a story of the plan; WFST-FR-00160 replaces WFST-FR-00043; WFST-FR-00166.
  - 4: a command closes a finding with a reason; a closed finding stays in the state file and the report; WFST-FR-00168 to WFST-FR-00171.
- Main session design, written as requirements per Change-request-3:
  - Commands `finding record`, `finding close`, `finding find`, and `finding list`; WFST-AR-00083 replaces WFST-AR-00059, WFST-AR-00084 replaces WFST-AR-00082; DD-011.
  - A repeated report is not refused: it records nothing and writes the existing ID and status; WFST-FR-00165.
  - UTC date stamp, WFST-FR-00167; findings do not affect the next work, WFST-FR-00172; `finding list`, WFST-FR-00173.
  - Status report section after the answers, WFST-AR-00085 replaces WFST-AR-00024; escaping, WFST-AR-00086.
  - `finding` record type after the answers and before the requests, DD-001; storage order, WFST-AR-00087; reader checks, WFST-AR-00088.
- Architect choices: `finding list` also writes the close reason of a closed finding; a new finding number is one more than the highest recorded; the vocabulary entry Security finding keeps these findings apart from the open findings of a task.
- Gaps accepted on 2026-12-01 by the product owner as recommended:
  - 1: `finding reopen` with a reason; WFST-FR-00174 to WFST-FR-00176; WFST-AR-00084, WFST-AR-00086, WFST-AR-00088, WFST-FR-00160, WFST-FR-00168, and WFST-FR-00173 edited in place; DD-011.
    - Architect choice: the record keeps only the latest reason, close or reopen, and no history; the git history of the state file holds earlier changes; DD-001.
  - 2: a retired task or story is a valid finding item; WFST-FR-00177; WFST-FR-00166 edited in place.
  - 3: agents give a finding location as a file plus a function or section name, never a line number; an instruction for the agent prompts in the agent integration work item, not a tool rule; noted in the work items of the state machine draft.
  - 4: the open findings of a task are labelled `open review findings` in `task show` and the status report; the flags keep their names; WFST-FR-00178.
- From the security findings test pass on 2026-12-01, edited in place:
  - Change-request-4: the task entries of the status report show their open review findings, WFST-AR-00085, escaped as in WFST-AR-00047, WFST-AR-00086.
  - Change-request-5: the reader refuses a finding whose number differs from its position in the recording order, WFST-AR-00088, which keeps WFST-FR-00163 correct.
- Gaps raised to the product owner on 2026-12-01, before the answers above:
  - A closed finding that returns, for example a regression, is reported as known and closed; no command reopens it.
  - A finding may be attached to a retired task or story, because the item still exists in the plan.
  - Exact matching on the location means a finding at a line that moved after an edit counts as new.
  - The task field open findings of WFST-FR-00009 and the security findings share the word finding.

## Test Pass of Security Findings

- Date: 2026-12-01.
- Scope: WFST-FR-00160 to WFST-FR-00178 and WFST-AR-00083 to WFST-AR-00088 in `tests/findings.rs`; scenario r in `tests/scenarios.rs`.
- No defect found.
- Change-request-4, for the architect: WFST-FR-00178 labels the open review findings of a task in the status report, but WFST-AR-00085 does not list them in the report, and the report does not show them; an ignored test states WFST-FR-00178 as written.
- Change-request-5, for the architect: the reader refuses finding IDs out of sequence, for example `Finding-1` then `Finding-3`, a check that WFST-AR-00088 does not list; the rule keeps WFST-FR-00163 sound, so it needs a requirement ID.
- Note: the superseded entry of WFST-AR-00082 names `finding record` and `finding close` but not `finding reopen`, which WFST-AR-00084 adds too.
- Resolved on 2026-12-01: Change-request-4, because the task lines of the status report now show each open review finding with its label, and WFST-AR-00085 and WFST-AR-00086 were updated; Change-request-5, because WFST-AR-00088 now lists the finding ID sequence rule.

## Migration Requirements

- Date: 2026-12-01.
- Every earlier requirement is committed, at e032a4a, so changed IDs are superseded.
- Product owner decisions of 2026-12-01:
  - 1: `import --file <path>` reads the state file record format leniently, with every value and consistency check of a normal load; WFST-FR-00180 replaces WFST-FR-00060; WFST-FR-00181 to WFST-FR-00184; WFST-FR-00061 stays.
  - 2: this work item builds the command only; the planner converts `gui_editor/docs/PLAN.md` in a later step, reviewed by the product owner; draft work items.
- Main session design, written as requirements per Change-request-3:
  - `import` only on an empty plan, WFST-FR-00185.
  - The import file may lie outside the application; WFST-AR-00089 and WFST-AR-00090 replace WFST-AR-00030, because reading that file broke WFST-AR-00030; the tool never writes it, WFST-AR-00091; links and irregular files refused, WFST-AR-00092.
  - Request records in the import file refused, WFST-FR-00186; the request log then holds only the import request, WFST-FR-00187.
  - Imported answer and finding dates kept, WFST-FR-00188; plan approval derived from the imported answers as on load, DD-001.
  - `Imported:` output line, WFST-FR-00189; `import` in the command list, WFST-AR-00093 replaces WFST-AR-00084; DD-011.
  - Scenario n uses `import`, `next`, and `task show`.
- Architect choices: every content problem of the import file, request records included, is `422 Unprocessable Content`; WFST-FR-00188 also keeps the dates of imported findings.
- Gaps answered on 2026-12-01 by the product owner:
  - 1: already met by the code; WFST-AR-00094 replaces the committed WFST-AR-00072 and names the import file.
  - 2: a state file or import file larger than 10,485,760 bytes is refused with 422 before it is read; WFST-AR-00095 and WFST-FR-00190.
  - 3: a date that is not a valid calendar date written as `YYYY-MM-DD` is refused in the state file and in an import file; WFST-AR-00096, and WFST-FR-00183 edited in place to apply it to import files.
  - 4: no undo command for an import, because the product owner reviews the import file before it is loaded, and git keeps the earlier state.
- From the migration test pass on 2026-12-01:
  - Defect-11: an import raises no gate lines, because it brings in finished work without finishing it; WFST-FR-00191 and WFST-FR-00192 replace the committed WFST-FR-00111 and WFST-FR-00112; WFST-FR-00193.
  - Defect-12: an import file path with a control or invisible character is refused with 400, WFST-FR-00194; any command whose normalized command would break the request log is refused with 400 before saving, WFST-AR-00097.
  - Defect-13: refusal messages escape only control and invisible characters, so a path shows as typed; WFST-AR-00098 replaces the committed WFST-AR-00035.
- Build integration, product owner decisions of 2026-12-02: the Apache-2.0 license; WFST-AR-00099 to WFST-AR-00109; DD-012.
  - The work item of the state machine draft also named a version rule, which no requirement covered.
  - Decided on 2026-12-02 by the product owner: devtools follows the version rule of `gui_editor`, GEDT-AR-00036; WFST-AR-00110 to WFST-AR-00112; the version is 0.2.0.
  - From the final build review on 2026-12-02, main session decision: a change to `devtools/Cargo.lock` alone changes the shipped binary, so it counts for WFST-AR-00110 (Nit-5); a base ref that starts with `-` is an input error under WFST-AR-00112 (Nit-4); both edited in place.
- Gaps raised to the product owner on 2026-12-01, before the answers above:
  - The import file path in a refusal message is cut at 64 characters, because WFST-AR-00072 shows in full only paths of the application.
  - No size limit on the import file.
  - No requirement checks the form of a date value in the state file or the import file.
  - An import cannot be undone by a command; the state file must be removed by hand.

## Test Pass of Migration

- Date: 2026-12-01.
- Scope: WFST-FR-00061, WFST-FR-00180 to WFST-FR-00190, and WFST-AR-00089 to WFST-AR-00096 in `tests/migration.rs`; scenario n in `tests/scenarios.rs`.
- Defects found, each with an ignored test that fails:
  - Defect-11: `import` writes no gate lines, though WFST-FR-00111 and WFST-FR-00112 ask for them after every accepted command; if the omission is intended, the architect exempts `import` in both requirements.
  - Defect-12: the import file path goes into the request log unchecked, so a control or format character in the path, a legal file name, saves a state file that every later command refuses with 422.
  - Defect-13: refusal messages escape paths with `escape_debug`, which also escapes quotes and apostrophes, so such a path is not shown as it is, WFST-AR-00094.
- Not tested: that the tool reads no other file outside the application, WFST-AR-00090; inspection only.
- Follow-up on 2026-12-01: Defect-12 and Defect-13 are fixed and run as regression tests; Defect-11 is resolved by WFST-FR-00191 to WFST-FR-00193, and its test now checks that an import writes no gate line.
  - New tests for WFST-FR-00194 and WFST-AR-00097; tests of superseded IDs renamed to WFST-AR-00068, WFST-AR-00070, WFST-AR-00083, WFST-AR-00085, WFST-AR-00089, WFST-AR-00090, WFST-AR-00093, WFST-AR-00098, WFST-FR-00191, and WFST-FR-00192.
  - Change-request-6, for the architect: WFST-AR-00098 escapes only Cc, Cf, Zl, and Zp "and no other character", but the tool also doubles each backslash, which keeps a typed `\n` apart from a line feed; an ignored test states the requirement as written.

## Test Pass of Build Integration

- Date: 2026-12-02.
- Scope: the version rule of `devtools/check_version.sh`, WFST-AR-00110, in `tests/version_rule.rs`.
- Defect-14, with an ignored test that fails: the manifest reader of `check_version.sh` misreads valid TOML forms of the package version, a literal string, a comment after the value, or a comment after the `[package]` header; the script fails closed, so the build breaks but no missing bump passes.
- Observation: the script compares the base branch tip with the working tree, which is right for a merge commit of the branch into the base branch; run on a branch head after the base branch moved on, it counts the base branch changes as changes of the branch.

## Agent Integration Requirements, Tool Part

- Date: 2026-12-02.
- Every earlier requirement is committed, at f91d720, so changed IDs are superseded.
- Product owner decisions of 2026-12-02:
  - 1: request IDs are built from a plan revision; the plan revision is the number of applied requests, WFST-FR-00195; the `revision` command prints it, WFST-FR-00196; WFST-AR-00116 replaces WFST-AR-00083; callers build `<caller>-r<revision>`, DD-003.
  - 2: every state-changing command names its caller with `--by`; a missing caller is 400, WFST-FR-00197; a caller other than `orchestrator`, `planner`, or `architect` is 403, WFST-FR-00198; WFST-AR-00117 replaces WFST-AR-00051 for the 403 kind; `--by` is part of the normalized command; DD-011.
  - 3: guard hooks and the agent prompt rewrite come next; not this step.
- Gaps raised to the product owner:
  - An agent restarted without its earlier request ID reads a new revision, so a change that was saved before a crash is applied a second time.
  - `--by` is declared by the caller, not proven, so it stops accidents but not a deliberate misuse; the guard hooks are the real control.
  - The tool does not check which caller may run which change, for example `architect` running `task add`.
  - Nothing says whether `--by` on a read-only command is refused.
    - Closed on 2026-12-02, Finding-7: the unknown-flag rule WFST-AR-00056 refuses it with 400.
- Agent integration step 2, guard hooks, main session design of 2026-12-02: WFST-AR-00119 to WFST-AR-00127 in the new Agent integration section; DD-013.
  - The guard binds `--by` to the real agent for the orchestrator, the planner, and the architect, which closes the self-declared label gap for these three agents, and limits the architect to read-only commands and `req status`.
  - Known limits recorded in DD-013: the developer, the tester, and the reviewer keep unrestricted Bash, which can run a changing command or write `PLAN_STATE.txt`; the developer can rebuild the tool that the orchestrator and the planner run.
  - Change-request-11, from the step 2 tester, Finding-1, High: the write guard also refuses paths with a `.claude` component, files named `CLAUDE.md`, and paths under `devtools/target`, so no agent can switch off its own guards; WFST-AR-00126 edited in place.
  - Change-request-12, from the step 2 tester, Finding-2, Medium: the guard refuses a command longer than 16,384 bytes before it tokenizes, because the tokenizer time grows with the square of the length; WFST-AR-00128.
  - Also edited in place: `==`, `''`-joined quotes, and a leading `=` refused for zsh options, WFST-AR-00122; a missing script and a NUL refused, WFST-AR-00120; trailing line feeds kept, WFST-AR-00129; both the file path and the notebook path checked, WFST-AR-00126.
  - Change-request-13, from the step 2 tester: Defect-21, a raw path match let `devtools/./target` and similar forms pass; Finding-5, High, the write guard allowed files that run code outside the guards, such as `~/.zshenv`, `.git/config`, `.git/hooks`, `CLAUDE.local.md`, and `.mcp.json`; WFST-AR-00126 rewritten in place to resolve paths and refuse paths outside the project and the listed parts and names; WFST-AR-00130 for the resolution; WFST-AR-00131 for the fail-closed project directory.
  - Defect-20: zsh `magicequalsubst` expands `=word` after `=` or `:` inside a value; WFST-AR-00122 now refuses `=` while the word built so far is empty or ends in `=` or `:`, which replaces the `==` clause.
  - Change-request-14, from the step 2 tester: the planner, the architect, and the business-analyst could write source files, build scripts, or `<app>/.cargo/config.toml` that run on someone else's build; their write guard now allows only `<app>/docs/<file path>`, WFST-AR-00132; DD-013 records the `docs-only` mode and the symbolic link limit.
  - From the step 2 review on 2026-12-02:
    - Change-request-15, Finding-8: the write guard refusals without an ID are folded into WFST-AR-00131, edited in place.
    - Change-request-16, Finding-9: bash `set -k` moves an unquoted `NAME=value` word into the program environment, so the guard refuses `=` outside single quotes; WFST-AR-00122 edited in place.
    - Change-request-17, Findings 10 and 12: `--app` and `--file` values that are empty, absolute, start with `-`, or have a `..` component are refused, WFST-AR-00133; WFST-AR-00132 also refuses a file name that does not end in `.md` or `.txt`; DD-004 notes that the two flags are paths.
    - Defect-22: `docs` in WFST-AR-00132 is matched with case; the text now says so.
    - Finding-11: Claude Code skips frontmatter hooks in four cases; recorded as a known limit in DD-013.
  - Known limit: build scripts such as `devtools/build.rs` run on the next build, and the developer and tester may write them; DD-013.
  - Known limit: a look-alike name on a case-insensitive file system with Unicode folding might reach the state file; the tool targets Linux; DD-013.
- Agent integration step 3, agent prompts, 2026-12-02:
  - Decided on 2026-12-02 by the product owner: a requirement becomes approved through the requirement approval gate only; after each architect run that hands off to the planner, the orchestrator asks once, records the answer per requirement ID, and the architect sets the statuses in approval mode and writes `Requirements approved` or `Requirements rejected`; the reviewer requirement review and the quality pass stay proposed.
  - The state machine draft and the Feature interaction section were updated to the prompts as built; no requirement changed.
  - Gaps between the prompts and the requirements are listed in the Open items of the state machine draft.
- Change-request-18, from the tester scenario trace of the new prompts, Defect-25 and Defect-35, on 2026-12-02: the committed WFST-FR-00097 reset the failed acceptance count on any answer about a story, such as defect decisions, tester questions, and gate answers, so the failed acceptance question after the third pass was never asked.
  - WFST-FR-00199 replaces WFST-FR-00097: only an answer without a question ID whose item key is the story, after the count has reached the limit of WFST-FR-00105, resets it; only the failed acceptance question of the tool has no question ID and is asked from the limit on.
  - The tool version is 0.4.0; scenario h of the state machine draft updated.
  - Change-request-19: WFST-FR-00199 edited in place to cite the limit of three in WFST-FR-00100, not WFST-FR-00105; the reset by a stop answer about a story is an open item of the draft, avoided by the orchestrator recording such answers under the first task of the story.
- Change-request-20 and documentation findings from the review of agent integration step 3, on 2026-12-02:
  - Finding-39, Major, security: the guard let the planner and the orchestrator run every tool command, so the planner could approve a requirement or the plan and bypass the product owner gates; WFST-AR-00134 and WFST-AR-00135 replace the committed WFST-AR-00123 with per-role lists; WFST-AR-00136 replaces WFST-AR-00127, which cited WFST-AR-00123; DD-013.
  - Finding-49: WFST-FR-00200 replaces the committed WFST-FR-00075, which cited the superseded WFST-FR-00097; WFST-FR-00201 replaces WFST-FR-00076, which cited WFST-FR-00075; the vocabulary entry Item key cites WFST-FR-00200.
  - Finding-50a: a rejected new draft requirement left REQUIREMENTS.md, so its number could be reused; the architect prompt now keeps rejected IDs in the retired table of the file, which follows the rule of the requirements-writing skill that a retired ID is never reused.
  - Finding-48 and Finding-47: the state machine draft brought up to date as built; scenarios a to z12 traced by the tester on 2026-12-02 in three rounds, all passed except z2, z3, z6, z7, and z12, which stay open under the deferred requirement review.
  - The review of the import file in migration mode counts as the requirement approval gate for the imported requirements.
  - Approving review nits: Finding-56, the draft vocabulary and references no longer name the requirement review or the Next work rule; Finding-54, an interrupted requirement approval gate is not resumed, an open item of the draft; Finding-57, only the product owner closes or reopens a security finding, from a main session.
- Change-request-8, from the review of agent integration step 1, on 2026-12-02:
  - Refusal order in three stages, argument shape, caller, then the rest; WFST-AR-00118; DD-010 consequences corrected, because the earlier order 400, 404, 403, 422, 409 put a 403 caller refusal after the value checks.
  - Change-request-9, from the tester on 2026-12-02: WFST-AR-00118 stage 3 edited in place to the order the code follows, files, state file, request log, values, then items and rules in each command's order, because an item is found only in the loaded state.
  - Change-request-10, from the tester on 2026-12-02: a malformed request ID and an argument that the request log cannot hold are argument shape, 400, checked before any file; WFST-AR-00118 edited in place.
  - An empty or blank `--by` names no caller and is refused with 400, like an empty `--app`; WFST-FR-00197 edited in place; DD-011.

## Story Mode Run on the First User Stories

- Date: 2026-12-02.
- Input: WFST-STORY-00001 to WFST-STORY-00009, all new; written from the charter alone, by the product owner answer recorded under item `plan`.
- `git show HEAD:devtools/docs/REQUIREMENTS.md` failed: "gitfile does not point to a valid repository"; every requirement counts as committed.
- Stopped before any requirement or story edit, because the stories conflict with built requirements; returned to the business-analyst.
- Story gaps returned:
  - Gap-1, security: the Scope assumption "no authentication or roles" contradicts WFST-FR-00197, WFST-FR-00198, and WFST-AR-00119 to WFST-AR-00137; no criterion covers the caller check or the guards.
  - Gap-2: WFST-STORY-00002-Criterion-3 "leaves every other task unchanged" contradicts WFST-FR-00018, which removes a retired task from the dependencies of other tasks.
  - Gap-3: WFST-STORY-00003-Criterion-7 "Product owner acceptance" contradicts the draft, where the tester and the reviewer run the acceptance pass and the product owner decides at the `Story done` gate; no acceptance date is stored.
  - Gap-4: WFST-STORY-00007-Criterion-1 "each scenario" contradicts WFST-AR-00081 and the product owner decision of 2026-11-30, which test only scenarios that use a tool command.
  - Gap-5: WFST-STORY-00009 is `new`, but the `gui_editor` plan is already in the tool and scenario n passed; Criterion-3 reviews the imported state, the draft reviews the import file before `import`.
- Proposed mapping for the next run, once the gaps are closed:
  - Covered by existing IDs: WFST-STORY-00001, WFST-STORY-00004, WFST-STORY-00006, most criteria of WFST-STORY-00002, WFST-STORY-00003, WFST-STORY-00005, and WFST-STORY-00009.
  - New requirements needed: requirement status transitions, WFST-STORY-00003-Criterion-5 and WFST-STORY-00001-Criterion-7; refusal reason with task, current state, and requested state, WFST-STORY-00002-Criterion-2; one task state change per command, WFST-STORY-00002-Criterion-3; answers never changed or deleted, WFST-STORY-00005-Criterion-5; tasks and their states in the coverage of a requirement, WFST-STORY-00003-Criterion-6; transition test coverage, one test command, and the untested scenario check, WFST-STORY-00007-Criterion-2 to WFST-STORY-00007-Criterion-4; agent definition rules, WFST-STORY-00008-Criterion-2, WFST-STORY-00008-Criterion-3, and WFST-STORY-00009-Criterion-3.
- The `devtools` plan state holds no requirement, so every mapped WFST ID needs `req status --status draft` and the approval gate before the planner can plan from it.

## Story Mode Run After the Gap Closure

- Date: 2026-12-02.
- Input: WFST-STORY-00001 to WFST-STORY-00009, all new, with Gap-1 to Gap-5 closed; product owner answers q-4:a, no acceptance date, and q-5:a, WFST-AR-00081 kept.
- The architect guard blocked `git show HEAD:devtools/docs/REQUIREMENTS.md`, so every existing requirement counts as committed; no statement was changed, only story traces were added.
- Story traces sit in the story table of the Traceability matrix and in the `Requirements` field of each story; the Traces to column was left unchanged for existing rows.
- New: WFST-FR-00202 to WFST-FR-00206 and WFST-AR-00139 to WFST-AR-00152.
- Code impact:
  - WFST-FR-00204: `set_requirement_status` in `src/plan.rs` accepts every status change today, including none to approved and retired to approved.
    - The allowed set follows the requirement states table of the state machine draft without its proposed draft to draft and approved to approved rows.
    - Test helpers that create a requirement as approved in one step need a draft step first.
  - WFST-AR-00139: the coverage line of the status report shows only implemented and verified, not the covering tasks.
  - WFST-AR-00144: `tests/scenarios.rs` lists untested scenarios in a comment; no test reads the scenario table.
- Interpretation: WFST-STORY-00009-Criterion-2 "with the item named" is met by WFST-FR-00184, because the line number names the record of the item.
- Every existing requirement other than the superseded ones, and every new one, was set to draft in the plan state, so the requirement approval gate covers 295 IDs.

## Story Acceptance Pass of WFST-STORY-00004

- Date: 2026-12-03.
- Test file: `devtools/tests/story_00004_story_acceptance_tester.rs`, run through the binary; every criterion and mapped requirement passes, with the re-check IDs WFST-AR-00157 and WFST-AR-00158.
- Change-request-21, for the architect: WFST-AR-00005 allows only gate lines followed by one signal or the requested data, but WFST-FR-00164, WFST-FR-00165, and WFST-FR-00189 ask for a result line before the next work answer of `finding record` and `import`.
  - `finding close` and `finding reopen` also write the finding line first, and no requirement names that line.
  - An ignored test states WFST-AR-00005 as written.

## Change-request-21, Result Lines

- Date: 2026-12-03.
- Source: product owner answer "Apply" of 2026-12-03, recorded under WFST-STORY-00004.
- `git show HEAD:devtools/docs/REQUIREMENTS.md` failed: "gitfile does not point to a valid repository"; every requirement counts as committed.
- Architect choice, matching `apply` in `src/cli.rs`: the result line stands first, before the gate lines; the product owner decides at the requirement approval gate.
- Superseded: WFST-AR-00005 by WFST-AR-00159, WFST-AR-00063 by WFST-AR-00160.
- New: WFST-AR-00161, the closed list of commands with a result line; WFST-FR-00207 and WFST-FR-00208, the result lines of `finding close` and `finding reopen`.
- Unchanged: WFST-FR-00164, WFST-FR-00165, and WFST-FR-00189 hold as written, because the result line stands before the next work answer; the vocabulary term Result line ties them to WFST-AR-00161.
- Code impact: none expected; tests that cite WFST-AR-00005 or WFST-AR-00063 move to the new IDs, and the ignored test of WFST-AR-00005 is replaced by a test of WFST-AR-00159.

## Change-request-22 and Change-request-23, Exit Status 2 Verification

- Date: 2026-12-03.
- Source: reviewer findings Major-1 and Major-2 of the WFST-STORY-00006 acceptance pass; product owner answers "Apply" of 2026-12-03, recorded under Task-10.
- The reviewer numbers 22 and 23 were free and are kept.
- `git show HEAD:devtools/docs/REQUIREMENTS.md` failed: "gitfile does not point to a valid repository"; every requirement counts as committed.
- Change-request-22, decision gap of DD-017: WFST-AR-00164 to WFST-AR-00166 state what DD-017 decides; the test name `exit_2` and the filter text stay in DD-017.
  - WFST-AR-00143 is unchanged: a run as root still uses one test command, with the filter of WFST-AR-00166.
  - Not applied, raised as an open question: Nit-3, the permission tests of WFST-AR-00009 that still pass as root.
- Change-request-23: WFST-AR-00007 superseded by WFST-AR-00162, the directory sync, verified by test, and WFST-AR-00163, the status report write, verified by inspection.
  - Architect choice, DD-018: inspection instead of a fault seam; the product owner decides at the requirement approval gate.
  - WFST-AR-00167 states the security consideration of the request: no caller input makes a write of the tool fail.
- Code impact: tests that cite WFST-AR-00007 move to WFST-AR-00162 or WFST-AR-00163; no change to the tool expected.
- Approved on 2026-12-03, product owner answer "Approve all": WFST-AR-00162 to WFST-AR-00167 approved, WFST-AR-00007 superseded with replacement WFST-AR-00162, DD-018 accepted.
  - The tool keeps one replacement ID; the superseded table names both WFST-AR-00162 and WFST-AR-00163.

## Change-request-24, Permission Tests of Exit Status 5

- Date: 2026-12-03.
- Source: planner change request from Nit-3 of the WFST-STORY-00006 acceptance review; product owner answer to Q-9 of 2026-12-03, recorded under WFST-STORY-00002: "Yes: the architect adds a requirement for the WFST-AR-00009 permission tests and renames the test filter of WFST-AR-00166".
- Approved requirements count as committed, because git cannot read this repository.
- New: WFST-AR-00168, the rule of WFST-AR-00164 for the tests of WFST-AR-00009.
- Superseded: WFST-AR-00166 by WFST-AR-00169, the filter that also leaves out the tests of WFST-AR-00168; WFST-AR-00165 by WFST-AR-00170, because WFST-AR-00165 cited WFST-AR-00166.
  - WFST-AR-00170 keeps the scope of WFST-AR-00165, the tests of WFST-AR-00164 only.
- DD-017 extended; the filter text `exit_2` becomes `unprivileged_only`.
- Not applied, raised as an open question: whether the failure message of a WFST-AR-00168 test names the cause and the filter.
- Code impact: the WFST-AR-00009 permission tests in `tests/command_line.rs` fail instead of returning early; the exit status 2 tests are renamed; the planned Task-19 and Task-14 move from WFST-AR-00165 and WFST-AR-00166 to the new IDs.
- Rejected on 2026-12-03 at the requirement approval gate, product owner answer "Option A": WFST-AR-00168 to WFST-AR-00170 retired and kept in the retired table; WFST-AR-00165 and WFST-AR-00166 stayed approved; the edits to REQUIREMENTS.md, USER_STORIES.md, and DD-017 were reverted.

## Change-request-25, No Test Run as uid 0

- Date: 2026-12-03.
- Source: product owner answer "Option A" of 2026-12-03 at the Change-request-24 gate: the devtools tests never run as root, uid 0, and the rootless Docker branch of `gui_editor/container/tool_image.sh` runs as a non-root user or refuses to run.
- `git show HEAD:devtools/docs/REQUIREMENTS.md` failed: "gitfile does not point to a valid repository"; every requirement counts as committed.
- New: WFST-AR-00171, no test run as uid 0; WFST-AR-00172, refusal of a tool image run that cannot avoid uid 0; WFST-AR-00173, files on the host belong to the host user.
- Superseded: WFST-AR-00165 by WFST-AR-00174, the failure message without the filter.
- Retired: WFST-AR-00166, the skip filter, because no run as uid 0 remains to skip.
- Unchanged: WFST-AR-00164 stays as the safeguard that makes a run as uid 0 fail; WFST-AR-00009, WFST-AR-00143, and WFST-AR-00162 hold as written.
  - Nit-3 of the WFST-STORY-00006 review is closed by WFST-AR-00171: the WFST-AR-00009 permission tests run only as a non-root user.
- Devtools requirements, not GEDT: the need concerns the tests of the tool; `gui_editor` owns the script, and no GEDT requirement states the container user.
- Architect choices, decided by the product owner at the approval gate: WFST-AR-00173 keeps the ownership intent that the script comment of `select_user_args` stated without an ID; DD-019 refuses rootless Docker and a host user with uid 0.
- Code impact: `select_user_args` in `gui_editor/container/tool_image.sh`; the exit status 2 helper drops `--skip exit_2` from its message, now `run_with_failed_sync` in `tests/cli_support/mod.rs` with the guard `assert_sync_can_fail`; documents that name `--skip exit_2`.
- Approved on 2026-12-03, product owner answer "Approve all": WFST-AR-00171 to WFST-AR-00174 approved, WFST-AR-00165 superseded with replacement WFST-AR-00174, WFST-AR-00166 retired, DD-017 change and DD-019 accepted.
  - The gate question stated that DD-019 refuses rootless Docker and a host user with uid 0 for every tool image command, `gui_editor` builds and tests included.

## Change-request-26, Failed Engine Query

- Date: 2026-12-03.
- Source: reviewer finding Minor-1 and Nit-1 of Task-20, WFST-STORY-00007; product owner answer "Fail closed" of 2026-12-03, recorded under Task-20.
- `git show HEAD:devtools/docs/REQUIREMENTS.md` failed: "gitfile does not point to a valid repository"; every requirement counts as committed.
- No requirement change: the refusal after a failed `docker info` is the means by which the script keeps WFST-AR-00173; DD-019 records the choice.
  - WFST-AR-00171 and WFST-AR-00172 hold as written: the container uid is never 0 on that path.
  - No GEDT requirement: GEDT-AR-00025 does not state the container user, as under Change-request-25.
- Scope as answered: a non-zero exit of `info`; a successful `info` without the rootless entry still counts as rootful Docker.
- Nit-1 applied: the DD-019 refusal covers every command of the script, `build` included.
- Documentation drift fixed: DD-017 Consequences and the Change-request-25 code impact name `run_with_failed_sync` and `assert_sync_can_fail` in `tests/cli_support/mod.rs`.
- WFST-AR-00167 stays Secondary, mandatory security from the product owner answer to Change-request-23; Task-19 of WFST-STORY-00006 covers the requirement, and the tool derives that story mapping from the task, WFST-FR-00045, so no trace changes.

## Change-request-27, Story State Diagram

- Date: 2026-12-04.
- Source: developer change request of Task-12, WFST-STORY-00007, called Change-request-1 in the developer report; product owner answer "Go with option a" of 2026-12-03, recorded under Task-12.
- Trigger: WFST-STORY-00007-Criterion-2 asks for a test of each allowed story transition, while WFST-AR-00141 names the transitions of the story state diagram, which left out transitions the tool allows.
- No requirement change: the story state diagram of the state machine draft is completed, and WFST-AR-00141 holds as written.
- Added, each checked against the rules: planned, in progress, waiting, ready for acceptance, and done to deferred, WFST-FR-00031; new story to ready for acceptance by `story add`, WFST-FR-00027; deferred to ready for acceptance, WFST-FR-00020, WFST-FR-00027, WFST-FR-00088; planned to waiting, WFST-FR-00026; in progress to planned and waiting to planned, WFST-FR-00013; waiting to ready for acceptance; ready for acceptance and done to planned, WFST-FR-00081.
  - Every transition the developer listed is allowed; none was left out.
- Labels widened on existing arrows, so that each pair of states has one arrow, as the completeness test of `tests/story_transitions.rs` needs.
- Not drawn: changes that keep the story state, and changes that only an imported state reaches, other than the entries to planned and deferred and the bring back of a deferred story to planned that the diagram already held.
- The diagram now holds 31 transitions instead of 18.
- WFST-STORY-00003-Criterion-2 also cites the story state machine of the draft; the tool behaviour is unchanged, so its acceptance needs no re-check.

## Rootless Docker With a Non-Zero Container uid

- Date: 2026-12-04.
- Source: product owner answer of 2026-12-04, recorded under WFST-AR-00172: "I want to be clear here: I want you to use docker for doing the builds and tests etc. I want you to use a non 0 uid in the container".
- `git show HEAD:devtools/docs/REQUIREMENTS.md` failed: "gitfile does not point to a valid repository"; every requirement counts as committed.
- New: WFST-AR-00176, build checks and tests run under rootless Docker.
- Superseded: WFST-AR-00173 by WFST-AR-00177, host ownership outside the storage that the engine manages; rootless Docker keeps image layers and volumes under subordinate uids, which the old text did not exclude.
- Unchanged: WFST-AR-00171 and WFST-AR-00172; the container uid stays non-zero, and a run that cannot reach a non-zero uid is still refused.
- Unchanged: the refusal after a failed `docker info`, "Fail closed"; the script needs the engine mode to choose between bind mounts and engine storage.
- Architect choice, DD-019: under rootless Docker, `--user <host uid>:<host gid>`, no writable bind mount, test output copied to the host by the Docker CLI.
- Not a requirement: inside the agent sandbox, `docker info` cannot reach the Docker socket; an environment matter for the product owner.
- Code impact: `select_user_args` and `run_in_tool_image` in `gui_editor/container/tool_image.sh`; `gui_editor/tests/pipeline/test_build_pipeline.sh`; the Container user bullet of `gui_editor/README.md`; Task-20 and Task-21 cover WFST-AR-00173.
