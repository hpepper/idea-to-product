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
- Gaps closed on 2026-11-29 under RCR-3 of 2026-11-27, from the checks the code makes:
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
  - The duplicate refusals within one kind stay, now under WFST-FR-00077 for stories and WFST-FR-00078 for tasks, per RCR-3.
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
- Design choices of the main session, recorded as decisions in DESIGN.md, with requirements per RCR-3:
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
- Resolved on 2026-11-29 by the main session: DD-001 now follows the record type order of `src/store.rs`: increments, requirements, stories, tasks, questions, answers.

## Test Pass of Persistence

- Date: 2026-11-29.
- Scope: WFST-AR-00010 to WFST-AR-00019, WFST-AR-00021 to WFST-AR-00029, WFST-AR-00038 to WFST-AR-00043, and the persistence part of WFST-AR-00030.
- Tests: `tests/persistence.rs` and `tests/status_report.rs`; the security review round trip with a hostile answer text passes.
- Defects found, each with an ignored test that fails:
  - DEF-1: `Workspace::save` writes the state file before it refuses a linked status report, so a refused command changes the state file; WFST-AR-00013 and WFST-AR-00039.
  - DEF-2: a read through `Workspace::for_reading` loads the state while the status report is a symbolic link; WFST-AR-00039.
  - DEF-3: the reader accepts fields in any order and numbers with a plus sign or a leading zero, and such a file does not write back byte-identical; WFST-AR-00040.
- Not testable in process: a power loss or a kill during the write of WFST-AR-00012; the tests cover a stale temporary file, a failed write, and readers during repeated saves.
