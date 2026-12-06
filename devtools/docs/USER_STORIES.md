# User Stories

## Introduction

### Purpose

Story cards for the workflow state tool, the `planstatemachine` binary of the `devtools` crate.
Readers are the product owner, the architect, and the developers of `devtools`.

### References

- Initial charter, source of the VoC entries: [01_initial_charter.md](01_initial_charter.md)
- Requirements: [REQUIREMENTS.md](REQUIREMENTS.md)
- State machine draft: [proposed_statemachine_draft.md](proposed_statemachine_draft.md)

### Vocabulary

- Acceptance criterion: Observable condition that shows the story is done, stated in the user's terms; identified by `WFST-STORY-nnnnn-Criterion-n`.
- Active story: Story in scope for planning and implementation.
- Agent: One of the business-analyst, architect, planner, developer, tester, reviewer, and orchestrator agents of the agent workflow.
- Gate line: Output line that tells the orchestrator which check or handoff the workflow needs before the next work.
- Item: A task, story, increment, or requirement whose state the tool keeps.
- Retired story: Story no longer wanted; kept so its requirements can be retired or reparented.
- Scenario: A path through the agent workflow listed in the scenario table of the state machine draft.
- State file: The file in the `docs` directory of an application that holds the workflow state of that application.
- Status report: The human-readable report that the tool generates from the state file.
- Story card: Captured idea with its root reason, before requirements exist.
- User story: As a <role>, I want <goal> so that <purpose>.
- VoC: Voice of customer; the source quote behind the story.
  - No opportunity assessment exists yet, so each VoC quotes the charter line as a product owner request of 2026-12-02.

## Product Context

### Goal

The agent workflow follows one tested state machine instead of rules spread over seven agent prompts.
Measurable outcomes, from the charter objectives:

- O1: 100 % of task, story, and requirement transitions enforced by code.
- O2: 100 % of the scenarios of the state machine draft that use a tool command proven by automated tests; the charter still says all scenarios until the product owner updates the charter.
- O3: The complete persisted data list survives a restart or a new session.
- O4: Zero planner runs spent only on recording a task state change.
- O5: Zero workflow state handling defects found by an audit.

### Stakeholders

- Agents: Primary users; send commands and read the next work.
- Orchestrator agent: Routes the agents by the next work answer and relays questions.
- Product owner: Directs the workflow, answers questions, and reads the status report.

### Scope

- In scope:
  - The `planstatemachine` binary of the `devtools` crate.
  - The state file and the generated status report of each application.
  - Automated tests for the state machine and every scenario of the state machine draft that uses a tool command (product owner decision of 2026-11-30, Q-5 answer of 2026-12-02).
  - The changes to the agent definitions that make the agents use the tool.
  - Moving the existing `gui_editor` plan into the tool.
- Out of scope:
  - Writing plan content such as the MVP scope, increments, or risks; the planner agent keeps writing them.
  - Reading or writing `USER_STORIES.md`, `REQUIREMENTS.md`, or source code.
  - Running agents, relaying questions, or talking to the product owner.
  - Git operations.
  - Any user interface other than the command line.
- Constraints:
  - Implementation language is Rust; committed files hold only Rust and Bash.
  - The state machine draft is the single design source; every rule has a scenario test.
- Assumptions:
  - One agent at a time changes the state of an application.
  - A state-changing command names its caller; guards bind the roles of the orchestrator, the planner, and the architect; the developer, tester, and reviewer are trusted to stay read-only (DD-013 of [DESIGN.md](DESIGN.md)).
  - The caller name is declared, not authenticated; a person or process with shell access to the repository can send any command.
  - The state file and the status report are committed to git, so the state holds no secrets or personal data beyond the free text of questions and answers.

## Plan State

### State Storage

#### WFST-STORY-00001 - As an agent, I want the workflow state of an application kept in one state file so that the state survives a restart or a new session

- Status: active
- Priority: Critical
- Description: Store task, story, increment, requirement, decision, and question state of one application in a state file that the tool alone writes.
- Root reason: Prose plan files lost state between sessions, which caused stops, loops, and lost decisions.
- What if not done: Every new session rebuilds the state from prose, and audits keep finding persisted state defects.
- VoC: Product owner request 2026-12-02: Store task, story, increment, requirement, decision, and question state of one application.
- Acceptance criteria:
  - WFST-STORY-00001-Criterion-1: After a restart, every item, answer, and pending question recorded before the restart is read back unchanged.
  - WFST-STORY-00001-Criterion-2: An interrupted write leaves the state file holding either the complete state before the command or the complete state after it.
  - WFST-STORY-00001-Criterion-3: A refused command leaves the state file unchanged.
  - WFST-STORY-00001-Criterion-4: An application without a state file reads as an empty plan, and a read-only command does not create the state file.
  - WFST-STORY-00001-Criterion-5: A line-based diff of the state file shows each changed item on its own lines.
  - WFST-STORY-00001-Criterion-6: A state file that is malformed or edited by hand into an invalid state is refused with a reason, and the tool changes nothing.
  - WFST-STORY-00001-Criterion-7: Item IDs stay stable; the tool never renumbers or reuses an ID.
- Dependent on: none
- Change note:
- Requirements: WFST-AR-00010 to WFST-AR-00013, WFST-AR-00016 to WFST-AR-00019, WFST-AR-00021 to WFST-AR-00023, WFST-AR-00026 to WFST-AR-00029, WFST-AR-00039 to WFST-AR-00046, WFST-AR-00048, WFST-AR-00049, WFST-AR-00067 to WFST-AR-00070, WFST-AR-00088 to WFST-AR-00090, WFST-AR-00095 to WFST-AR-00097, WFST-FR-00009, WFST-FR-00021, WFST-FR-00077, WFST-FR-00078, WFST-FR-00200 to WFST-FR-00202, WFST-FR-00204

### Task Transitions

#### WFST-STORY-00002 - As an agent, I want the tool to apply task state changes and refuse disallowed ones so that the workflow cannot skip or reorder steps

- Status: active
- Priority: Critical
- Description: Apply the task transitions of the state machine draft by command, and refuse every transition the draft does not allow.
- Root reason: Order of operations defects cluster in the prompts, and only code enforces order reliably.
- What if not done: Agents keep moving tasks to states the workflow does not allow, and O1 and O5 stay unmet.
- VoC: Product owner request 2026-12-02: Apply task state transitions and refuse the transitions the state machine does not allow.
- Acceptance criteria:
  - WFST-STORY-00002-Criterion-1: Every task transition that the state machine draft allows is accepted.
  - WFST-STORY-00002-Criterion-2: Every task transition that the state machine draft does not allow is refused with a reason naming the task, its current state, and the requested state.
  - WFST-STORY-00002-Criterion-3: Each task is its own instance; a change to one task leaves the state of every other task unchanged.
  - WFST-STORY-00002-Criterion-4: A command with an unknown command name, unknown flag, missing required flag, or malformed value is refused, and the state stays unchanged.
  - WFST-STORY-00002-Criterion-5: A refused command exits with a status that differs from an accepted command, so an agent detects the refusal without parsing text.
  - WFST-STORY-00002-Criterion-6: Repeating a state-changing command after a lost response does not apply the change twice.
  - WFST-STORY-00002-Criterion-7: A state-changing command that names no caller is refused, and the state stays unchanged.
  - WFST-STORY-00002-Criterion-8: A state-changing command whose caller is not the orchestrator, the planner, or the architect is refused, and the state stays unchanged.
- Dependent on: WFST-STORY-00001
- Change note: 2026-12-04, WFST-AR-00171 retired (product owner decision, option B of the read-only mount). 2026-12-04, WFST-AR-00210 replaces WFST-AR-00009 with verification by inspection (product owner decision).
- Requirements: WFST-AR-00001, WFST-AR-00004, WFST-AR-00006, WFST-AR-00008, WFST-AR-00031, WFST-AR-00033, WFST-AR-00034, WFST-AR-00049, WFST-AR-00050, WFST-AR-00054 to WFST-AR-00058, WFST-AR-00061, WFST-AR-00071, WFST-AR-00073, WFST-AR-00074, WFST-AR-00093, WFST-AR-00094, WFST-AR-00098, WFST-AR-00116 to WFST-AR-00118, WFST-AR-00125, WFST-AR-00159, WFST-AR-00210, WFST-FR-00002 to WFST-FR-00007, WFST-FR-00009, WFST-FR-00011 to WFST-FR-00019, WFST-FR-00022 to WFST-FR-00024, WFST-FR-00070 to WFST-FR-00072, WFST-FR-00117, WFST-FR-00135 to WFST-FR-00138, WFST-FR-00141 to WFST-FR-00152, WFST-FR-00195 to WFST-FR-00198, WFST-FR-00205, WFST-FR-00206

### Derived State

#### WFST-STORY-00003 - As the product owner, I want story, increment, and requirement coverage state derived from the task states so that no agent has to record them by hand

- Status: active
- Priority: Critical
- Description: Derive story and increment states from task states, and requirement coverage from the tasks that name each requirement.
- Root reason: Hand-recorded story and increment states drift from the task states.
- What if not done: The planner spends a run on every state change, and O4 stays unmet.
- VoC: Product owner request 2026-12-02: Derive story, increment, and requirement coverage state. If all tasks in a story are finished then the state instance for the story of those tasks will be moved to 'ready for acceptance' state.
- Acceptance criteria:
  - WFST-STORY-00003-Criterion-1: When all tasks of a story are finished, the story becomes ready for acceptance without a further command.
  - WFST-STORY-00003-Criterion-2: Story states follow the story state machine of the draft: planned, in progress, waiting, ready for acceptance, done, deferred, or retired.
  - WFST-STORY-00003-Criterion-3: An increment is done only when every active story of the increment is done.
  - WFST-STORY-00003-Criterion-4: A command that tries to set a derived story or increment state directly is refused.
  - WFST-STORY-00003-Criterion-5: Requirement states are draft, approved, superseded, or retired, and a disallowed requirement transition is refused.
  - WFST-STORY-00003-Criterion-6: The coverage of each requirement lists the tasks that name the requirement and their states.
  - WFST-STORY-00003-Criterion-7: A passed story acceptance pass moves a ready for acceptance story to done.
- Dependent on: WFST-STORY-00002
- Change note:
- Requirements: WFST-AR-00055, WFST-AR-00093, WFST-AR-00139, WFST-AR-00157, WFST-AR-00158, WFST-FR-00020, WFST-FR-00025 to WFST-FR-00029, WFST-FR-00031 to WFST-FR-00034, WFST-FR-00045 to WFST-FR-00047, WFST-FR-00050 to WFST-FR-00052, WFST-FR-00054 to WFST-FR-00057, WFST-FR-00073, WFST-FR-00074, WFST-FR-00079 to WFST-FR-00096, WFST-FR-00204

## Agent Guidance

### Next Work

#### WFST-STORY-00004 - As the orchestrator agent, I want the tool to answer the next work of a plan with its gate lines so that I route agents without deriving the answer from prose

- Status: active
- Priority: Critical
- Description: Answer which agent does which work next, and which gate the workflow needs first, from the current state.
- Root reason: Agents derive the next step from prose rules in seven prompts, and the derivations disagree.
- What if not done: The workflow keeps stopping or looping on the wrong next step.
- VoC: Product owner request 2026-12-02: Answer the next work of a plan, with the gate lines the workflow needs.
- Acceptance criteria:
  - WFST-STORY-00004-Criterion-1: The next work answer names exactly one next-step signal, or the requested data, for the current state.
  - WFST-STORY-00004-Criterion-2: The same state always gives the same next work answer.
  - WFST-STORY-00004-Criterion-3: Gate lines come before the next-step signal, one item per line.
  - WFST-STORY-00004-Criterion-4: Every accepted state-changing command answers with the gate lines and the next work, so the agent needs no second request.
  - WFST-STORY-00004-Criterion-5: When pending questions block the plan, the answer is `Ask product owner` with one line per pending question.
  - WFST-STORY-00004-Criterion-6: Free text from commands appears in the output escaped, so a value cannot add an output line.
  - WFST-STORY-00004-Criterion-7: A help command lists exactly the commands and flags the tool accepts.
- Dependent on: WFST-STORY-00002, WFST-STORY-00003, WFST-STORY-00005
- Change note:
- Requirements: WFST-AR-00062, WFST-AR-00064, WFST-AR-00065, WFST-AR-00076 to WFST-AR-00080, WFST-AR-00159 to WFST-AR-00161, WFST-FR-00100 to WFST-FR-00110, WFST-FR-00114 to WFST-FR-00116, WFST-FR-00132, WFST-FR-00133, WFST-FR-00191 to WFST-FR-00193, WFST-FR-00199

### Questions and Answers

#### WFST-STORY-00005 - As an agent, I want product owner answers and pending questions recorded so that I never ask a question the product owner already settled

- Status: active
- Priority: Critical
- Description: Record pending questions and product owner answers per item, and answer which recorded answer settles an item.
- Root reason: Answers given in one session were lost or asked again in the next.
- What if not done: The product owner answers the same question repeatedly, and agents act on assumptions that an answer overrode.
- VoC: Product owner request 2026-12-02: Record product owner answers and pending questions, and answer which recorded answer settles an item.
- Acceptance criteria:
  - WFST-STORY-00005-Criterion-1: A recorded answer keeps its date, the asking agent, the item it settles, the question, and the answer text.
  - WFST-STORY-00005-Criterion-2: Asking which answer settles an item returns every recorded answer for that item.
  - WFST-STORY-00005-Criterion-3: Recording an answer to a pending question removes the question from the pending list.
  - WFST-STORY-00005-Criterion-4: A pending question lists its options and its proposed default.
  - WFST-STORY-00005-Criterion-5: Recorded answers are never changed or deleted by a later command, so the answers form an audit trail.
- Dependent on: WFST-STORY-00001
- Change note:
- Requirements: WFST-AR-00037, WFST-FR-00041, WFST-FR-00120 to WFST-FR-00129, WFST-FR-00131, WFST-FR-00134, WFST-FR-00139, WFST-FR-00140, WFST-FR-00203

### Status Report

#### WFST-STORY-00006 - As the product owner, I want a human-readable status report generated after every change so that I read the same current state as the agents

- Status: active
- Priority: Critical
- Description: Regenerate a Markdown status report from the state file after every accepted state-changing command.
- Root reason: People and agents read different, hand-kept summaries of the plan.
- What if not done: The product owner cannot see the plan state without asking an agent, and hand-kept summaries drift.
- VoC: Product owner request 2026-12-02: Generate a human-readable status report after every change.
- Acceptance criteria:
  - WFST-STORY-00006-Criterion-1: After every accepted state-changing command, the status report shows the new state.
  - WFST-STORY-00006-Criterion-2: The status report shows the next work, pending questions, increments, stories, tasks, requirement coverage, and recorded answers.
  - WFST-STORY-00006-Criterion-3: The status report states that the tool generates the report and that the report is not edited by hand.
  - WFST-STORY-00006-Criterion-4: Free text in the status report is escaped, so a value cannot change the Markdown structure or inject markup.
  - WFST-STORY-00006-Criterion-5: When the state file is saved and the report write fails, the tool reports the failed write with a distinct exit status, and the next accepted command regenerates the report.
- Dependent on: WFST-STORY-00001, WFST-STORY-00004
- Change note: 2026-12-04, WFST-TR-00164 and WFST-TR-00174 replace WFST-AR-00164 and WFST-AR-00174 (test requirements take the TR type); WFST-AR-00184 and WFST-AR-00185 replace WFST-AR-00162 and WFST-AR-00163, WFST-TR-00183 added, and WFST-AR-00171 retired (product owner decision, option B of the read-only mount). 2026-12-04, WFST-TR-00183 retired (product owner decision: no read-only mount). 2026-12-04, WFST-AR-00209 replaces WFST-AR-00185 with verification by inspection, and WFST-TR-00164 and WFST-TR-00174 retired (product owner decision: exit status 2 verified by inspection).
- Requirements: WFST-AR-00014, WFST-AR-00015, WFST-AR-00025, WFST-AR-00038, WFST-AR-00047, WFST-AR-00052, WFST-AR-00053, WFST-AR-00085, WFST-AR-00086, WFST-AR-00139, WFST-AR-00157, WFST-AR-00158, WFST-AR-00184, WFST-AR-00209, WFST-FR-00007, WFST-FR-00130

## Adoption

### Verification

#### WFST-STORY-00007 - As the product owner, I want every scenario of the state machine draft that uses a tool command proven by an automated test so that prompt or code changes need no manual audit

- Status: active
- Priority: Critical
- Description: Run each scenario of the state machine draft that uses a tool command as an automated test of the tool; the agent integration work item checks the other scenarios by tracing.
- Root reason: Four prompt-only fix rounds each closed and opened about the same number of defects.
- What if not done: Every change needs a manual audit, and regressions reach the workflow unnoticed.
- VoC: Product owner request 2026-12-02: Prove every scenario of the state machine draft with an automated test.
- Acceptance criteria:
  - WFST-STORY-00007-Criterion-1: Each scenario of the state machine draft that uses a tool command has at least one automated test that names the scenario.
  - WFST-STORY-00007-Criterion-2: Each allowed and each refused transition of the task, story, and requirement state machines has an automated test.
  - WFST-STORY-00007-Criterion-3: The tests run with one command and fail when any scenario fails.
  - WFST-STORY-00007-Criterion-4: A scenario that uses a tool command, added to the draft without a test, is reported as a gap.
- Dependent on: WFST-STORY-00002, WFST-STORY-00003, WFST-STORY-00004, WFST-STORY-00005
- Change note: 2026-12-04, WFST-TR-00081, WFST-TR-00140 to WFST-TR-00144, WFST-TR-00164, WFST-TR-00174, and WFST-TR-00177 replace the AR IDs with the same numbers (test requirements take the TR type); WFST-TR-00183 added, and WFST-AR-00171 and WFST-AR-00172 retired (product owner decision, option B of the read-only mount); WFST-AR-00099 retired. 2026-12-04, WFST-TR-00183 retired (product owner decision: no read-only mount). 2026-12-04, WFST-TR-00164 and WFST-TR-00174 retired (product owner decision: exit status 2 verified by inspection).
- Requirements: WFST-TR-00081, WFST-AR-00102, WFST-AR-00103, WFST-TR-00140 to WFST-TR-00144, WFST-AR-00176, WFST-TR-00177

### Agent Definitions

#### WFST-STORY-00008 - As the product owner, I want the agent definitions to use the tool so that the prompts name commands and leave the rules to the tool

- Status: active
- Priority: Critical
- Description: Change the agent definitions so that agents record state and read the next work through the tool.
- Root reason: Rules spread over seven prompts disagree, and the tool and prompts must not become two rule sources.
- What if not done: The tool exists but agents keep following prose rules, and no objective improves.
- VoC: Product owner request 2026-12-02: The changes to the agent definitions that make the agents use the tool.
- Acceptance criteria:
  - WFST-STORY-00008-Criterion-1: Every agent that changes workflow state does so only through tool commands.
  - WFST-STORY-00008-Criterion-2: The orchestrator routes by the next work answer of the tool.
  - WFST-STORY-00008-Criterion-3: No agent definition restates a state machine rule that the tool enforces.
  - WFST-STORY-00008-Criterion-4: Recording a task state change needs no planner run.
  - WFST-STORY-00008-Criterion-5: No agent edits the state file or the status report directly.
  - WFST-STORY-00008-Criterion-6: Each agent runs only the tool commands of its role.
  - WFST-STORY-00008-Criterion-7: No agent approves a requirement or the plan in place of the product owner.
- Dependent on: WFST-STORY-00004, WFST-STORY-00005, WFST-STORY-00006
- Change note: 2026-12-04, WFST-AR-00175 replaces WFST-AR-00145 (product owner decision on Deviation-1 of Task-15); WFST-AR-00178 to WFST-AR-00182 added (product owner request of 2026-12-04: requirement sources and conflict reports); WFST-TR-00138 replaces WFST-AR-00138 (test requirements take the TR type); WFST-TR-00186 replaces WFST-TR-00138. 2026-12-06, WFST-AR-00211 replaces WFST-AR-00134 and WFST-AR-00212 added (product owner decision, option 2: the orchestrator closes and reopens security findings on a product owner answer); WFST-TR-00213 replaces WFST-TR-00186.
- Requirements: WFST-AR-00119 to WFST-AR-00122, WFST-AR-00124 to WFST-AR-00126, WFST-AR-00128 to WFST-AR-00133, WFST-AR-00135, WFST-AR-00137, WFST-AR-00146 to WFST-AR-00150, WFST-AR-00175, WFST-AR-00178 to WFST-AR-00182, WFST-AR-00211, WFST-AR-00212, WFST-TR-00213

### Migration

#### WFST-STORY-00009 - As the product owner, I want the existing `gui_editor` plan moved into the tool so that work on `gui_editor` continues without losing a decision

- Status: active
- Priority: Value adding
- Description: Import the current `gui_editor` plan state, answers, and decisions into a state file.
- Root reason: The `gui_editor` plan is the only plan in progress, and the workflow must keep its history.
- What if not done: `gui_editor` stays on prose rules, or restarts its plan and loses decisions.
- VoC: Product owner request 2026-12-02: Moving the existing `gui_editor` plan into the tool.
- Acceptance criteria:
  - WFST-STORY-00009-Criterion-1: After the import, every task, story, increment, answer, and pending question of the `gui_editor` plan is in the state file with its ID and state.
  - WFST-STORY-00009-Criterion-2: An import that cannot map an item is refused with the item named, and the state stays unchanged.
  - WFST-STORY-00009-Criterion-3: The product owner reviews the import file that the planner prepares before the import runs and work on `gui_editor` continues.
- Dependent on: WFST-STORY-00001, WFST-STORY-00002, WFST-STORY-00003, WFST-STORY-00005
- Change note:
- Requirements: WFST-AR-00091, WFST-AR-00092, WFST-AR-00151, WFST-AR-00152, WFST-FR-00061, WFST-FR-00180 to WFST-FR-00190, WFST-FR-00194
