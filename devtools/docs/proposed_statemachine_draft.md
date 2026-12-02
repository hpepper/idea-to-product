# Proposed Workflow State Machine

## Introduction

### Purpose

This document proposes the state machine that the idea-to-product agents follow, from a raw request to reviewed code.
It covers the current agent files in `.claude/agents/` plus the fixes proposed after the third audit and the requirement lifecycle, and lists the scenarios used to check the design.

### Vocabulary

- Acceptance pass: Tester and reviewer run over a whole story after its last task is done.
- Approved requirement: Requirement that passed requirement review and, for a substantive change, product owner approval; the only kind the planner plans from.
- Binding answer: Product owner answer that overrides an agent rule for the item it answers.
- Charter: Product owner document `<app>/docs/01_initial_charter.md` with the vision, mission, scope, and objectives of an application.
- Committed requirement: Requirement whose ID appears in `REQUIREMENTS.md` at git `HEAD`.
- Definition of done: Task field that names the story acceptance criteria and requirement clauses the task covers.
- Draft requirement: New or substantively changed requirement that has not passed requirement review and approval.
- Editorial change: Requirement change that keeps the meaning, for example wording or a typo; never changes a number, boundary, actor, or interface.
- Event: Agent output signal, read from its Next step line, together with the sender and mode.
- Gate: Point where the orchestrator asks the product owner to decide before the chain continues.
- Main path: Planning, tasks through developer, tester, and reviewer with their defect and review rounds, and acceptance passes.
- Opportunity assessment: Product owner document `<app>/docs/02_opportunity_*.md` with the voice of the customer, developer, business, and other stakeholders; the primary source of the stories.
- Product owner: The user.
- Quality pass: Requirement review over every approved requirement, started by the product owner.
- Requirement review: Reviewer check of new and changed requirements against the requirements-writing skill checklist and traceability.
- Stop: Off-path event that halts the chain and asks the product owner a question with fixed options.
- Substantive change: Requirement change that changes the meaning; any change to a number, boundary, actor, or interface is substantive.
- Superseded requirement: Committed requirement replaced by an approved requirement with a new ID.
- Waiting: Task state for work that must not start until the product owner or an external event clears it.

### References

- [01_initial_charter.md](01_initial_charter.md): charter of the workflow state tool.
- [REQUIREMENTS.md](REQUIREMENTS.md): requirements of the workflow state tool.
- [orchestrator.md](../../.claude/agents/orchestrator.md): routing, event table, stops, gates, session start.
- [planner.md](../../.claude/agents/planner.md): modes, state transitions, Next work rule, `PLAN.md` structure.
- [requirements-writing skill](../../.claude/skills/requirements-writing/SKILL.md): requirement IDs and identifier changes.
- [USER_STORIES_template.md](../../.claude/doc_templates/USER_STORIES_template.md): story fields.
- [gui_editor/docs/PLAN.md](../../gui_editor/docs/PLAN.md): existing plan used for the migration scenario.

### Overview

- **[Workflow state tool](#workflow-state-tool):** the `planstatemachine` binary that enforces this state machine: input, output, agent use, work items, and open questions.
- **[Design principles](#design-principles):** rules that keep the state machine small.
- **[Ownership](#ownership):** who writes which file.
- **[Chain](#chain):** agents and the main path.
- **[Signals](#signals):** every Next step signal and its sender.
- **[Requirement states](#requirement-states):** requirement lifecycle from draft to verified, superseded, or retired.
- **[Requirement changes](#requirement-changes):** editorial and substantive changes, review, approval, the quality pass, and a problem found during work.
- **[Task states](#task-states):** the stored work state with transitions.
- **[Story and increment states](#story-and-increment-states):** states derived from task states.
- **[Stops](#stops):** off-path events and their options.
- **[Restart safety](#restart-safety):** rules that make a second run harmless.
- **[Session start](#session-start):** how a new session resumes.
- **[Persisted data](#persisted-data):** what `PLAN.md` must hold.
- **[Scenarios](#scenarios):** the scenario set and the status of each.
- **[Open items](#open-items):** known limits of this proposal.

## Workflow state tool

The workflow state tool is the `planstatemachine` binary of the `devtools` crate in this directory.
It stores the workflow state of one application, applies the commands agents send, refuses every change this state machine does not allow, and answers which work comes next.
The rules move from the agent prompts into tested Rust code; the prompts keep only which command to run and how to act on its output.
The [charter](01_initial_charter.md) states the objectives, and [REQUIREMENTS.md](REQUIREMENTS.md) states the requirements.

### Input

- One command per invocation: `planstatemachine <command> [<subcommand>] --app <application directory> [--request <request ID> --by <caller>] [flags]`.
- Every value is a named flag; a list repeats its flag, for example `--depends Task-1 --depends Task-2`; [DD-011](DESIGN.md#dd-011-command-flags) lists the flags.
- A request ID with every state-changing command, so that a repeated command after a restart changes nothing.
- The state file of the application, in its `docs` directory, which only the tool reads and writes.

| Command group | Commands | Purpose |
| --- | --- | --- |
| Acceptance | `acceptance record` | Record a story acceptance pass as passed or failed, with its test files. |
| Answers | `answer record`, `answer find` | Record a product owner answer with its item key; find the answers that settle an item. |
| Findings | `finding record`, `finding find`, `finding close`, `finding reopen`, `finding list` | Record a security finding for later; check whether a finding is already recorded; close or reopen a finding with a reason; list every finding. |
| Migration | `import` | Create the state of an empty plan from an import file in the state file record format that the planner prepares. |
| Next work | `next` | Answer the next work. |
| Plan items | `story add`, `story defer`, `story retire`, `story bring-back`, `story reopen`, `task add`, `task update` | Create and change stories and tasks, with dependencies and definitions of done. |
| Queries | `task show`, `story show`, `report` | Read one task or one story, or print the status report. |
| Questions | `question add`, `question list` | Store pending product owner questions; list them. |
| Requirements | `req status` | Set the status of a requirement: draft, approved, superseded, or retired. |
| Task state | `task state` | Change a task state, with a wait reason for waiting. |

### Output

- Exit status 0 when done, 2 when the change was saved but the status report or the directory sync failed, 4 for a refused command, and 5 for a system error; [DD-010](DESIGN.md#dd-010-http-style-status-mapping) maps each refusal kind.
- For an accepted command, standard output holds one `key: value` item per line: the gate lines, `Story done` and `Increment done`, then the next work answer, or the requested data.
- For a refused command, the first line of standard error holds an HTTP-style status and the reason, and the state file is unchanged.
- After every accepted state change, a regenerated status report in the `docs` directory of the application, readable by people and by agents without a shell.

```mermaid
flowchart LR
    AG["agent"] -->|"command, app, request ID"| TOOL["planstatemachine"]
    TOOL -->|"accepted: gate lines, next-step signal or data, exit 0"| AG
    TOOL -->|"refused: reason on stderr, exit non-zero"| AG
    TOOL --> SF[("state file")]
    TOOL --> SR[("status report")]
```

### Agent use

| Agent | Commands | When | Access |
| --- | --- | --- | --- |
| architect | `req status` | After requirement review and approval, to set draft, approved, superseded, or retired. | Existing guard hook, extended to allow `planstatemachine req`. |
| business-analyst | None; reads the status report | Before asking, to find recorded answers. | Read only. |
| developer | `task show`, `answer find`, `finding find` | At the start of a task, and before raising a question, a change request, or a security finding. | Existing Bash. |
| orchestrator | `task state`, `answer record`, `finding record`, `acceptance record`, `next` | At every task state change, after every product owner answer, and to pick the next action. | New guarded Bash that allows only `planstatemachine`. |
| planner | `story`, `task`, `question`, `answer record`, `import`, `next` | In plan, re-plan, defect, decision, and migration modes. | New guarded Bash that allows only `planstatemachine`. |
| reviewer | `task show`, `story show`, `answer find`, `finding find` | At the start of a review, and before reporting a finding again. | Existing Bash. |
| tester | `task show`, `story show`, `answer find`, `finding find` | At the start of a test round or acceptance pass, and before reporting a finding again. | Existing Bash. |

- The orchestrator calls the tool directly for task state changes and recorded answers, so the planner no longer runs for them.
- The planner state update mode and record mode disappear; the planner keeps writing plan content in `PLAN.md`.
- The orchestrator acts on the tool output in one fixed order: record the answer or state, run the gate lines, then take the next action.

### Work items

High-level work, in order, to reach a working tool used by the agents:

- Answer the open questions below and approve the charter and the requirements.
- Add stable identifiers to story acceptance criteria and to opportunity assessment voice entries, in the templates and in the `gui_editor` documents.
- Write `devtools/docs/DESIGN.md`: state file format, command set, data model, and module structure.
- Build the data model and the task state transitions, with unit tests for every allowed and refused change.
- Add story, increment, and requirement coverage derivation, with unit tests.
- Add the next work rule and the gate lines, with unit tests.
- Add answers, questions, and findings, with unit tests.
- Add persistence: the state file, interrupted-write safety, request IDs, and the status report.
- Add the command line, exit status, and output format.
- Turn every scenario in the scenario table that uses a tool command into an automated test, WFST-AR-00081.
- Test the scenarios without a tool command in the agent integration work item.
- Add the tool to the build: tool image, format, lint, dependency checks, and version rule.
  - Done on 2026-12-02: a separate CI workflow, [DD-012](DESIGN.md#dd-012-separate-ci-workflow), WFST-AR-00099 to WFST-AR-00109.
  - Done on 2026-12-02: the version rule of `gui_editor` applies to devtools, checked on every pull request, WFST-AR-00110 to WFST-AR-00112.
- Add the guard hooks for the orchestrator and the planner, and extend the architect hook.
- Rewrite the agent definitions to use the tool, and remove the prose rules the tool now enforces.
  - The agent prompts give a security finding location as a file plus a function or section name, never a line number, so that a finding stays the same finding after an edit moves its line.
- Add the `import` command for migration, WFST-FR-00180.
- Move the `gui_editor` plan into the tool: the planner converts `gui_editor/docs/PLAN.md` into an import file, the product owner reviews it, and `import` loads it.
- Run the workflow on one real story end to end, then run an independent audit of the agents and the tool.

### Open questions

- Q5 Performance target: the longest acceptable time for one command on a plan of a given size.

Answered on 2026-11-27, recorded as decisions in [DESIGN.md](DESIGN.md):

- Q1 State file format: Rust standard library only, see DD-001.
- Q2 Status report: a separate file next to `PLAN.md`, see DD-002.
- Q3 Request IDs: the caller builds them, see DD-003.
- Q4 Orchestrator shell access: Bash guarded to `planstatemachine`, see DD-004.

## Design principles

- The product owner's opportunity assessment and charter are the source of every story; each story quotes its voice entry in the `VoC` field.
- The orchestrator automates the main path only.
  Every other event stops the chain and asks the product owner.
- The workflow state tool stores the task state and the requirement status in the state file of the application.
  Story, increment, and requirement coverage states are derived from them.
- The planner plans only from approved requirements.
- Only the workflow state tool writes the state file and the status report, and every state change goes through the tool.
- The planner is the only writer of the plan content in `<app>/docs/PLAN.md`.
- Every agent starts with no memory, so everything an agent needs is in the handoff or in a file it reads.
- A second run of any agent with the same input changes nothing that the first run already changed.
- A product owner answer is binding for the item it answers.
- Agents never commit to git; the product owner commits by hand at any time.
- Only the orchestrator talks to the product owner, so every question is relayed and every answer is recorded.

## Ownership

| File or field | Writer | Readers |
| --- | --- | --- |
| `<app>/docs/01_initial_charter.md` | product owner | business-analyst, architect, planner |
| `<app>/docs/02_opportunity_*.md` | product owner | business-analyst, architect |
| `<app>/docs/DESIGN.md` architecture decisions | architect | all agents |
| `<app>/docs/DESIGN.md` own decision entries | developer, planner, tester | all agents |
| `<app>/docs/PLAN.md` plan content | planner | architect, developer, orchestrator |
| `<app>/docs/PLAN_STATE.txt` state file | workflow state tool | workflow state tool |
| `<app>/docs/PLAN_STATUS.md` status report | workflow state tool | all agents, product owner |
| Production code | developer | reviewer, tester |
| `<app>/docs/REQUIREMENTS.md`, including status and change history | architect | developer, planner, reviewer, tester |
| Test code | developer, tester | reviewer |
| `<app>/docs/USER_STORIES.md` Requirements field | architect | developer, planner, reviewer, tester |
| `<app>/docs/USER_STORIES.md` other story fields | business-analyst | all agents |

## Chain

The diagram is the state machine of the chain.
Each box is a state: the agent, in its mode, that holds control.
Each arrow is a transition: the signal that agent emits, routed by the orchestrator.
The product owner decision points are on the left, the requirement states in the middle, and the work on the right.

```mermaid
flowchart LR
    subgraph POD["Product owner decisions"]
        START(["Product owner input"])
        CRSTOP{"Stop: requirement or story problem"}
        APPROVE{"Requirement approval gate"}
        PLANOK{"Plan or re-plan approval"}
        SELECT{"Select quality pass findings"}
        OTHERSTOP{"Stop: Blocked, loop limit, refusal, security finding"}
        GATES{"Gates: story done, increment done"}
    end

    subgraph REQ["Stories and requirements"]
        BA["business-analyst"]
        ARC["architect, story or change request mode"]
        REVR["reviewer, requirement review"]
        REVQ["reviewer, quality pass"]
        ARCA["architect, approval mode"]
    end

    subgraph WORK["Planning and work"]
        PLN["planner"]
        DEV["developer"]
        TST["tester, task mode"]
        REV["reviewer, task mode"]
        TSTA["tester, acceptance mode"]
        REVA["reviewer, acceptance mode"]
        DONE(["Plan complete"])
    end

    START -->|"opportunity assessment or charter updated"| BA
    START -->|"direct request or bug"| BA
    START -->|"improve a named requirement"| ARC
    START -->|"review the requirements"| REVQ
    START -->|"continue"| PLN

    BA -->|"Hand off to architect: new, changed, retired stories"| ARC
    BA -->|"Hand off to planner for defect"| PLN
    ARC -->|"Hand off to business-analyst: story gaps"| BA
    ARC -->|"Hand off to reviewer for requirement review"| REVR
    REVR -->|"request changes"| ARC
    REVR -->|"approve, substantive"| APPROVE
    REVR -->|"approve, editorial only"| ARCA
    REVQ -->|"findings"| SELECT
    SELECT -->|"selected findings as change request"| ARC
    APPROVE -->|"approve or reject"| ARCA
    ARCA -->|"Hand off to planner, or for re-plan"| PLN
    ARCA -->|"No requirement change, or rejected: restart requesting agent"| DEV
    ARCA -->|"No requirement change, or rejected: restart requesting agent"| TST
    ARCA -->|"No requirement change, or rejected: restart requesting agent"| REV

    PLN -->|"Ask product owner"| PLANOK
    PLANOK -->|"decision mode"| PLN
    PLN -->|"Hand off to developer"| DEV
    PLN -->|"Story acceptance"| TSTA
    PLN -->|"Story done, Increment done"| GATES
    GATES -->|"continue"| PLN
    PLN -->|"Plan complete"| DONE

    DEV -->|"Hand off to tester"| TST
    TST -->|"Hand off to developer: defects"| DEV
    TST -->|"Hand off to reviewer"| REV
    REV -->|"code findings"| DEV
    REV -->|"test findings"| TST
    REV -->|"approve: task done"| PLN

    TSTA -->|"Story accepted"| REVA
    TSTA -->|"Story acceptance failed"| PLN
    REVA -->|"test findings"| TSTA
    REVA -->|"approve, or code findings"| PLN

    PLN -->|"Hand off to architect: change request"| CRSTOP
    DEV -->|"Hand off to architect: change request"| CRSTOP
    TST -->|"Hand off to architect: change request"| CRSTOP
    REV -->|"Hand off to architect: change request"| CRSTOP
    TSTA -->|"Hand off to architect: change request"| CRSTOP
    REVA -->|"Hand off to architect: change request"| CRSTOP
    CRSTOP -->|"Apply"| ARC
    CRSTOP -->|"Reject and continue: restart requesting agent"| DEV
    CRSTOP -->|"Reject and continue: restart requesting agent"| TST
    CRSTOP -->|"Reject and continue: restart requesting agent"| REV

    DEV -->|"Blocked, loop limit, security finding"| OTHERSTOP
    TST -->|"Blocked, loop limit, security finding"| OTHERSTOP
    REV -->|"Blocked, loop limit, security finding"| OTHERSTOP
    OTHERSTOP -->|"Continue, Re-plan task, Record for later"| PLN
```

- A problem with a requirement or a story found by the developer, tester, or reviewer, in task or acceptance mode, or by the planner, always goes to the change request stop.
  - Apply starts the architect in change request mode.
  - A requirement problem then follows the requirement review and approval path.
  - A story problem makes the architect return `Hand off to business-analyst` with the story gap, and the business-analyst hands the corrected story back to the architect.
  - Reject and continue restarts the requesting agent with the binding answer; the diagram draws this edge only to the developer, tester, and reviewer, but it applies to the planner and the acceptance modes too.
- `Ask product owner` from any agent other than the planner relays the question and restarts the same agent; the diagram leaves out these self-loops.
- Stop, as an option at every product owner decision, halts the chain; the diagram leaves out these edges.
- The orchestrator routes every output through its event table and never edits files.
- The workflow state tool answers every accepted state change and every `next` command with the next step: a product owner question, an acceptance pass, the next task, a waiting report, or plan complete.
  - The diagram draws these next-step signals from the planner box; the orchestrator reads them from the tool output.
- Story done and increment done are gates; the tool writes them as gate lines before its next step.
- Every requirement change passes requirement review before the planner sees it; see [Requirement changes](#requirement-changes).

## Signals

| Signal | Sender | Meaning |
| --- | --- | --- |
| Approve, approve with nits, request changes | reviewer | Verdict on a task, an acceptance pass, or a requirement review, with findings split by area. |
| `Ask product owner` | any agent, workflow state tool | Questions for the product owner; the tool stores pending questions with their question ID, item key, options, and default. |
| `Blocked` | developer, reviewer, tester | Work cannot continue for a reason no agent can fix. |
| `Done` | business-analyst | Question answered or request out of scope; no handoff. |
| `Hand off to architect` | developer, planner, reviewer, tester | Requirement change request; always a stop. |
| `Hand off to architect` | business-analyst | New, changed, and retired stories for story mode. |
| `Hand off to business-analyst` | architect | Story gaps the architect cannot resolve. |
| `Hand off to developer` | tester, workflow state tool | Next planned or in progress task, or task defects. |
| `Hand off to planner` | architect | Requirements for a first plan. |
| `Hand off to planner for defect` | business-analyst | Bug against an existing story. |
| `Hand off to planner for re-plan` | architect | Requirement changes for an existing plan. |
| `Hand off to reviewer` | tester | Task verified. |
| `Hand off to reviewer for requirement review` | architect | Proposed: new and changed requirement IDs, each classed editorial or substantive. |
| `Hand off to tester` | developer, workflow state tool | Task implemented, or a verified task that needs a fresh test report. |
| `Increment done` | workflow state tool | Gate line: every story of the increment is done or retired, and at least one story is not retired. |
| `No requirement change` | architect | Approved change request needs no substantive requirement change; an editorial clarification may come with it. |
| `Plan complete` | workflow state tool | Every story is done, retired, or deferred. |
| `Plan waiting` | workflow state tool | Work remains, but no task can start and no story can start acceptance; names each blocked task and story. |
| `Refused` | planner | Proposed: a state update broke a transition rule; always a stop. |
| `Requirements updated` | architect, approval mode | Proposed: editorial changes recorded, or a direct request handled, with no effect on the plan. |
| `Security finding` | developer, reviewer, tester | Proposed: security issue outside the task scope; always a stop after the current event. |
| `State updated` | planner | State change recorded; take the pending next action. |
| `Story acceptance` | workflow state tool | Start the acceptance pass of the named story, with its re-check requirement IDs. |
| `Story acceptance failed` | tester | Acceptance pass found defects. |
| `Story accepted` | tester | Acceptance pass found no defects. |
| `Story done` | workflow state tool | Gate line: the story passed acceptance. |

## Requirement states

The architect stores the status of each requirement in `REQUIREMENTS.md`: draft, approved, superseded, or retired.
The workflow state tool derives implemented and verified for each approved requirement from the task and story states, and shows them in the status report.

```mermaid
stateDiagram-v2
    direction LR
    state approved {
        state "not implemented" as notImplemented
        [*] --> notImplemented
        notImplemented --> implemented: every covering task done
        implemented --> verified: every mapped story passed acceptance
        verified --> implemented: acceptance set back to pending
        implemented --> notImplemented: rework or new covering task added
    }

    [*] --> draft: architect writes a new requirement
    draft --> draft: review findings fixed
    draft --> approved: review passed and product owner approved
    draft --> [*]: product owner rejects a new requirement
    draft --> approved: product owner rejects a change, previous text restored
    approved --> approved: editorial change, review confirms meaning kept
    approved --> draft: substantive change to an uncommitted requirement, same ID
    approved --> superseded: replacement with a new ID approved
    approved --> retired: retirement approved
    draft --> retired: retirement approved before first approval
    superseded --> [*]
    retired --> [*]
```

| From | To | Trigger | Who sets it |
| --- | --- | --- | --- |
| approved | approved | Editorial change; requirement review confirms the meaning is kept | architect, approval mode |
| approved | draft | Substantive change to an uncommitted requirement; previous text kept in the change history | architect, change request or story mode |
| approved | retired | No active story traces to it, or the product owner retires it; retirement approved | architect, approval mode |
| approved | superseded | Substantive change to a committed requirement; the replacement with a new ID is approved | architect, approval mode |
| draft | approved | Requirement review passed and the product owner approved | architect, approval mode |
| draft | approved | Product owner rejected the change; the previous approved text is restored | architect, approval mode |
| draft | discarded | Product owner rejected a new requirement; the ID is never reused | architect, approval mode |
| draft | draft | Requirement review findings fixed | architect, change request or story mode |
| draft | retired | Retirement approved before the first approval | architect, approval mode |

- A substantive change to a committed requirement never edits it in place.
  The architect writes a draft with a new ID that records the ID it replaces; the old requirement stays approved until the replacement is approved, then becomes superseded.
- Implemented and verified are never written by the architect; they follow from the work.
- Coverage ignores retired tasks and every task of a retired story, done or not.
- A requirement stays not implemented while any other task that covers one of its clauses is not done.
- A requirement that no other task covers is neither implemented nor verified, so a requirement covered only by done tasks of a retired story is not implemented.

## Requirement changes

Every requirement change has one path, whatever its source.

```mermaid
flowchart LR
    S1([Story change]) --> ARC[architect]
    S2([Change request approved at a stop]) --> ARC
    S3([Direct improvement request]) --> ARC
    S4([Quality pass finding selected]) --> ARC
    ARC --> CL{Editorial or substantive?}
    CL --> REV[reviewer, requirement review]
    REV -->|request changes| ARC
    REV -->|substantive, approve| GATE{Product owner approval}
    REV -->|editorial only, approve| APP[architect, approval mode]
    REV -->|class wrong| ARC
    GATE -->|approve or reject| APP
    APP -->|substantive approved| PLN[planner, plan or re-plan]
    APP -->|editorial only, or rejected| BACK[requesting agent, or report to product owner]
```

### Sources

- Story change: the business-analyst hands off new, changed, or retired stories; the architect runs in story mode.
- Change request: an agent raised it during work, and the product owner chose apply at the stop.
- Direct improvement request: the product owner asks to improve a named requirement; session start routes it to the architect in change request mode with the request as the source.
- Quality pass: the product owner asks to review the requirements; the reviewer checks every approved requirement against the skill checklist, the product owner selects which findings to fix, and the selection goes to the architect as one change request.

### Classification

- The architect classes every change as editorial or substantive before writing it.
- Any change to a number, boundary, actor, trigger, or interface is substantive, whatever its size.
- The reviewer checks the class; a change it finds substantive goes back to the architect as substantive.
- Editorial: same ID, same status, entry in the change history, no product owner approval, no re-plan.
- Substantive: the identifier change rules of the requirements-writing skill apply, then requirement review, then the product owner approval gate, then a re-plan.

### Requirement review

- The reviewer runs in requirement review mode on the new and changed requirement IDs, or on every approved requirement in a quality pass.
- The checklist is the requirements-writing skill: atomic, testable, abstract, traceable, no untagged constraint, consistent with the other requirements and the stories.
- Request changes returns the findings to the architect; three rounds without approval is a loop limit stop.
- The reviewer never edits requirements.

### Approval gate

- The orchestrator asks the product owner to approve each substantive change, with the old text, the new text, the class, the affected stories, and the done tasks that cite the requirement.
- Approve: the architect sets the status, and hands off to the planner for a plan or re-plan.
- Reject: the architect restores the previous text or discards the draft, and the answer is binding for the agent that requested the change.
- A change request from an agent passes two product owner decisions.
  The stop decides whether to change the requirement at all; the approval gate confirms the text the architect wrote.
- All substantive changes of one architect run go to one approval question.

### Problem found during work

A developer or tester who finds a problem in a requirement while working on task T raises a change request.
T keeps its state, in progress or verified, until the product owner and the architect decide.

```mermaid
flowchart LR
    AG[developer or tester on task T] -->|Hand off to architect| STOP{Stop: product owner}
    STOP -->|Reject and continue| RS1[agent restarts with the binding answer, requirement as written]
    STOP -->|Stop| HALTED([chain stopped, T keeps its state])
    STOP -->|Apply| ARC[architect, change request mode]
    ARC --> CL{class}
    CL -->|editorial| REV1[requirement review]
    REV1 --> NRC[No requirement change, with clarified text]
    NRC --> RS2[agent restarts, T state unchanged, no re-plan]
    CL -->|substantive| REV2[requirement review]
    REV2 --> GATE{approval gate}
    GATE -->|reject| RS3[previous text restored, agent restarts with the binding answer]
    GATE -->|approve| RP[planner, re-plan]
    RP --> T1[T covers the changed clause: new definition of done, T to planned, Next work rule restarts T]
    RP --> T2[done tasks that cite the requirement: rework task, story acceptance pending]
    RP --> T3[stories linked only by a shared interface: new acceptance pass]
```

- Scenarios z10, z11, and z12 describe these paths; none is audited yet.
- The change request waiting at the stop is not persisted; see [Open items](#open-items).

## Task states

Task state is stored in the state file of the workflow state tool.
The tool applies every change, and refuses any change the table below does not allow.

```mermaid
stateDiagram-v2
    direction LR
    state "planned" as Planned
    state "in progress" as InProgress
    state "verified" as Verified
    state "done" as Done
    state "waiting" as Waiting
    state "retired" as Retired

    [*] --> Planned: plan, re-plan, defect, failed acceptance
    Planned --> InProgress: planner Hand off to developer
    InProgress --> Verified: tester Hand off to reviewer
    Verified --> Done: reviewer approves
    Verified --> InProgress: reviewer code findings, or tester defects in a test-only round
    InProgress --> Planned: re-plan changed the definition of done
    Verified --> Planned: re-plan changed the definition of done
    Planned --> Waiting: re-plan, decision, or migration with a reason
    InProgress --> Waiting: decision with a reason
    Verified --> Waiting: decision with a reason
    Waiting --> Planned: decision clears the reason
    Planned --> Retired: story retired, or task rejected
    InProgress --> Retired: story retired
    Verified --> Retired: story retired
    Waiting --> Retired: story retired, or task rejected
    Done --> [*]
    Retired --> [*]
```

| From | To | Trigger | Who sets it |
| --- | --- | --- | --- |
| in progress | planned | Re-plan changed the definition of done | planner, re-plan mode |
| in progress | retired | Story retired | planner, re-plan mode |
| in progress | verified | Tester `Hand off to reviewer` | planner, state update mode |
| in progress | waiting | Product owner answer with a wait reason | planner, decision mode |
| planned | in progress | Planner `Hand off to developer`, plan approved, dependencies done | planner, state update mode |
| planned | retired | Story retired, or product owner rejected the task | planner, re-plan or decision mode |
| planned | waiting | Wait reason from a re-plan, a decision, or migration | planner, re-plan, decision, or migration mode |
| verified | done | Reviewer approves | planner, state update mode |
| verified | in progress | Reviewer code findings, or tester defects in a test-only round | planner, state update mode |
| verified | planned | Re-plan changed the definition of done | planner, re-plan mode |
| verified | retired | Story retired | planner, re-plan mode |
| verified | waiting | Product owner answer with a wait reason | planner, decision mode |
| waiting | planned | Product owner answer clears the reason | planner, decision mode |
| waiting | retired | Story retired, or product owner rejected the task | planner, re-plan or decision mode |

When a task is retired, the planner removes it from the `depends on` list of every other task, or replaces it with the task that takes over its work.

## Story and increment states

Story states are derived from task states and the story acceptance field, in this order of precedence.
Retired tasks are ignored.

```mermaid
stateDiagram-v2
    direction LR
    state "planned" as Planned
    state "in progress" as InProgress
    state "waiting" as Waiting
    state "ready for acceptance" as Accepting
    state "done" as Done
    state "deferred" as Deferred
    state "retired" as Retired

    [*] --> Planned
    [*] --> Deferred
    Deferred --> Planned: brought back with a named increment, acceptance pending
    Deferred --> Retired
    Planned --> InProgress: first task starts
    InProgress --> Waiting: every task not done is waiting
    Waiting --> InProgress: a wait is cleared
    InProgress --> Accepting: last task done, acceptance pending
    Planned --> Accepting: story has no tasks
    Accepting --> InProgress: acceptance failed, defect tasks added
    Accepting --> Done: acceptance passed
    Done --> Accepting: shared interface change, acceptance set to pending
    Done --> InProgress: rework or defect task added
    Planned --> Retired
    InProgress --> Retired
    Waiting --> Retired
    Accepting --> Retired
    Done --> Retired
```

- retired: the story is retired.
- deferred: the story is in the deferred list; the story has no increment, and each of its tasks is done or retired.
- waiting: every task that is not done is waiting.
- done: every task is done, or the story has no tasks, and the story acceptance passed.
- ready for acceptance: every task is done, or the story has no tasks, and the story acceptance is pending.
- planned: every task is planned.
- in progress: any other combination.

Story changes, see [REQUIREMENTS.md](REQUIREMENTS.md#story-and-increment-state):

- Retire: the story becomes retired, and every task of the story that is not done is retired; a story that is already retired cannot be retired again.
- Defer: the story loses its increment, and every task of the story that is not done is retired.
- Bring back from the deferred list: only with a named increment; the story becomes active with acceptance pending.
- Add a task: the story acceptance becomes pending.
- Re-plan: can set the story acceptance back to pending with re-check requirement IDs.
- Acceptance result, passed or failed: refused unless the story is ready for acceptance.

An increment is done when every story in it is done or retired.
A deferred story has no increment, so increment done never considers it.
A cleanup task for a retired story belongs to an active story.

## Stops

A stop halts the chain and asks one self-contained question with fixed options.
The answer is binding: the agent that is started again must not raise the same item again.

```mermaid
flowchart LR
    EV[Off-path event] --> Q{Product owner}
    Q -->|Apply| ARC[architect, change request mode]
    Q -->|Reject and continue| AG[same agent, input plus binding answer]
    Q -->|Re-plan task| PLN[planner, decision mode]
    Q -->|Record for later| PLNR[planner records the finding]
    Q -->|Continue| AG
    Q -->|Stop| HALTED([Chain stopped])
    ARC --> PLNP[planner, re-plan mode]
```

| Event | Options | Effect |
| --- | --- | --- |
| `Blocked` | Continue, stop | Continue starts the same agent with its input and the answer, for example a fixed environment. |
| Loop limit | Re-plan task, accept findings, stop | Proposed: re-plan task changes or splits the task; accept findings lets the reviewer approve with the findings recorded. |
| `Refused` | Stop | Proposed: a refusal is a design defect; the product owner decides outside the chain. |
| Requirement approval gate | Approve, reject | Proposed: approve sets the status and starts the plan or re-plan; reject restores the previous text or discards the draft. |
| Requirement change request | Apply, reject and continue, stop | Apply runs the architect with the answer as source; reject restarts the agent with the binding answer. |
| `Security finding` | Raise change request, record for later, stop | Proposed: record for later makes the planner store the finding; the current task continues. |
| Third failed acceptance pass | Continue, wait, stop | Proposed: wait sets the story's open tasks to waiting with the answer as reason. |

## Restart safety

An agent can be started again with its original input after a question or a stop.
A second run must change nothing that the first run already changed.

- Every agent that writes files asks all its questions before it writes any file.
- The planner stores its questions in the pending questions section of `PLAN.md` and answers them in decision mode, without the original input.
- Proposed: the planner records each applied input in an applied inputs list in `PLAN.md`, with mode, source, and date, and skips an input it already applied.
- Proposed: the business-analyst hands off every story whose `Requirements` field is empty, not only the stories it touched in this run.
- Developer and tester restarts read the current working tree, so repeated edits converge.
- Proposed: only the orchestrator has `AskUserQuestion`, so no subagent can ask a question that is not relayed and recorded.

## Session start

A new session reads the product owner request first, then the plan.

```mermaid
flowchart LR
    PO([Product owner input]) --> R{Kind of input}
    R -->|opportunity assessment or charter updated| BA[business-analyst, reads both documents, app from the input or asked]
    R -->|direct request or bug| BA
    R -->|improve a named requirement| ARC[architect, change request mode]
    R -->|review the requirements| QP[reviewer, quality pass]
    R -->|continue| P{PLAN.md exists?}
    P -->|no| ASK[Ask the product owner for a request]
    P -->|yes| PLN[planner, resume mode]
    PLN --> M[migrate if needed]
    M --> Q{Pending questions?}
    Q -->|yes| RELAY[relay, then planner decision mode]
    Q -->|no| NW[Next work rule]
    NW --> OUT[acceptance pass, next task, plan waiting, or plan complete]
```

- Proposed: session start always goes through the planner in resume mode, so the approval check, migration, and pending questions are handled in one place.
- A task in progress restarts the developer; a verified task restarts the tester, so that a fresh tester report exists for the reviewer.
- Proposed: the task row keeps a one-line change summary per changed file, so a reviewer in a new session can attribute hunks without the old developer report.

## Persisted data

The state file of the workflow state tool, `<app>/docs/PLAN_STATE.txt`, holds the workflow state a later run or session needs; the tool regenerates the status report `<app>/docs/PLAN_STATUS.md` from it.
`<app>/docs/PLAN.md` keeps only the plan content that the planner writes, for example MVP scope, increments, task descriptions, sizes, and risks.

| Part | Content | Requirements |
| --- | --- | --- |
| Answers | Every product owner answer, verbatim, with date, asking agent, question, item key, and question ID | WFST-FR-00125 |
| Pending questions | Question ID, item key, question text, options, and default | WFST-FR-00120 |
| Plan approval | Recorded from an answer with the item key `plan` and the approval marker | WFST-FR-00126 |
| Recorded security findings | Findings recorded for later, with reporting agent, task, and date | WFST-FR-00043 |
| Request log | Each applied request ID with the output of its first run | WFST-FR-00001 |
| Requirements | Requirement ID, status, and replacement ID | WFST-FR-00050, WFST-FR-00052 |
| Stories | Story fields in plan order | WFST-FR-00025 |
| Tasks | Task fields in plan order | WFST-FR-00009 |

Story, increment, and requirement coverage states are derived, never stored.

`<app>/docs/REQUIREMENTS.md` holds, for each requirement, the status (draft, approved, superseded, retired), the replaced ID when it replaces one, and a change history with each change, its class, and the previous text.
The previous text lets a rejected change be restored.

Other persisted items:

- The architect writes `none, traceability gap` into the `Requirements` field of a story it flags, so the flag survives later runs.
- The planner records test files from acceptance passes with the story.
- Migration expands short requirement IDs to the full `FEAT-TYPE-nnnnn` form.

## Scenarios

Status values:

- Passed: the third audit traced the scenario through the current files without a defect.
- Fixed by proposal: the third audit found a defect that this proposal removes.
- Open: not yet traced.

The Tool commands column names the `planstatemachine` commands a scenario uses; WFST-AR-00081 requires a passing automated test of those commands.
A scenario with none (agent integration) is tested in the agent integration work item.

| ID | Scenario | Expected path | Tool commands | Status |
| --- | --- | --- | --- | --- |
| a | Opportunity assessment and charter of a new application to first increment done, with plan approval | Session start, business-analyst turns each voice entry into a story with its `VoC` quote, architect story mode, planner plan mode, approval question, Next work rule, tasks, acceptance passes, gates. | `req status`, `story add`, `task add`, `next`, `answer record`, `task state`, `acceptance record` | Fixed by proposal: no entry point for a new request |
| b | Story with three tasks, normal path | Each task planned, in progress, verified, done; then ready for acceptance, acceptance pass, done, story done gate. | `task state`, `next`, `acceptance record` | Passed |
| c | Tester defect, reviewer code round, reviewer test-only round, product defect in a test-only round | Defects keep the task in progress; code findings set verified to in progress; test-only round keeps verified; a product defect in it sets verified to in progress. | `task state`, `next` | Passed |
| d | Developer change request, product owner applies, re-plan affects the task in progress | Stop, architect change request mode, re-plan sets the task to planned with a new definition of done, Next work rule restarts it. | `answer record`, `task update`, `task state`, `next` | Passed |
| e | Developer change request, product owner rejects | Stop, developer restarted with the binding answer, does not raise the request again. | `answer record`, `answer find` | Fixed by proposal: answer was not binding |
| f | Requirement change reaches a done story only through a shared interface | Re-plan sets the story acceptance to pending and records the re-check IDs; the acceptance pass tests the changed interface. | `story reopen`, `next`, `acceptance record` | Fixed by proposal: pass was not told about the change |
| g | Business-analyst retires a story whose task has changed files | Re-plan retires the tasks, fixes dependent tasks, asks about a cleanup task and the active story that owns it; cleanup is tested for absent behavior. | `story retire`, `question add`, `answer record`, `task add` | Fixed by proposal: dependent tasks stuck, absence not testable |
| h | Story acceptance fails three times, product owner continues | Defect tasks after each failure, counter reaches three, question, decision mode resets the counter. | `acceptance record`, `task add`, `next`, `answer record` | Passed |
| i1 | Session ends with a task in progress | Resume mode, Next work rule names the task, developer restarts on the current tree with the open findings. | `task state`, `next`, `task show` | Fixed by proposal: open findings lost |
| i2 | Session ends with a task verified | Resume mode, tester restarts, reviewer attributes hunks from the recorded change summaries. | `task state`, `next`, `task show` | Fixed by proposal: code went unreviewed |
| i3 | Session ends with a pending planner question | Resume mode relays the question, planner decision mode applies the answer. | `question add`, `question list`, `answer record`, `next` | Passed |
| j | Developer `Blocked`, product owner continues | Stop, developer restarted with the answer. | `answer record` | Passed |
| k | Trivial bug against a done story | Session start routes the bug to the business-analyst, defect mode adds a defect task, acceptance pending, approval question. | `task add`, `question add`, `answer record`, `next` | Fixed by proposal: no entry point while work was open |
| l | Story flagged as a traceability gap | Flag stored in the `Requirements` field; planner asks once to defer or send back; answer recorded. | `question add`, `answer record`, `story defer` | Fixed by proposal: flag was lost |
| m | Story already satisfied by existing code | No tasks, story ready for acceptance, acceptance pass, done. | `story add`, `next`, `acceptance record` | Passed |
| n | First session on the existing `gui_editor/docs/PLAN.md` | Resume mode migrates in rounds of four questions; T-53, T-61, and T-48 become waiting with their recorded reasons. | `import`, `next`, `task show` | Fixed by proposal: waits could not be expressed |
| o | Change request during an acceptance pass | Stop; on apply, re-plan either adds tasks or keeps the story ready for acceptance for a new pass. | `answer record`, `task add`, `next` | Open |
| p | Loop limit on a task | Stop with re-plan task, accept findings, or stop; none of them repeats the failed round. | `answer record`, `task update`, `task state` | Fixed by proposal: continue repeated the failure |
| q | Planner refuses a state update | `Refused`, stop. | `task state`, refused | Fixed by proposal: no refusal signal |
| r | Security finding outside the task scope | `Security finding` stop after the current event; record for later lets the task continue. | `answer record`, `finding find`, `finding record` | Fixed by proposal: finding looped the task |
| s | Every remaining task waits or depends on a waiting task | Next work rule writes `Plan waiting`; the orchestrator reports the waits; no question in state update mode. | `task state`, `next` | Fixed by proposal: question in a mode that forbids questions |
| t | Planner restarted after a stop in re-plan, defect, or record mode | Applied inputs list skips the input; no duplicate tasks or counts. | `task add` and `acceptance record`, each repeated with its request ID | Fixed by proposal: duplicates |
| u | Business-analyst restarted after a question | Questions asked before writing; second run finds no new edits to make. | none (agent integration) | Fixed by proposal: stories marked changed or duplicated |
| v | Architect sends story gaps back, business-analyst runs again | Business-analyst hands off every story with an empty `Requirements` field. | none (agent integration) | Fixed by proposal: first run stories dropped |
| w | Product owner rejects a defect task | Decision mode retires the task. | `answer record`, `task state` | Fixed by proposal: task could not be retired |
| x | Session starts on an unapproved plan with planned tasks | Resume mode finds no approval and asks for it before any task starts. | `next`, `task state`, refused, `answer record` | Fixed by proposal: approval check skipped |
| y1 | Product owner adds, changes, and removes voice entries in the opportunity assessment | Session start, business-analyst compares the entries with the `VoC` quotes: new story, changed story, and retired story after the product owner confirms the removal; architect story mode, requirement review, approval gate, re-plan. | `req status`, `story add`, `story retire`, `task add` | Open: new in this proposal |
| y2 | Product owner brings a request that the opportunity assessment does not cover | Business-analyst writes the story with the request as its `VoC` quote and date, and asks the product owner to add the need to the opportunity assessment. | none (agent integration) | Open: new in this proposal |
| z1 | Product owner asks to tighten a committed, verified requirement | Session start, architect change request mode, substantive, draft with a new ID that records the old ID, requirement review, approval gate, new ID approved and old superseded, re-plan adds rework for done tasks that cite the old ID, story acceptance pending, acceptance pass. | `req status`, `task add`, `story reopen`, `acceptance record` | Open: new in this proposal |
| z2 | Product owner asks to fix the wording of a requirement | Architect classes it editorial, reviewer confirms the meaning is kept, same ID and status, change history entry, `Requirements updated`, no re-plan. | none (agent integration) | Open: new in this proposal |
| z3 | Editorial claim that changes a number | Reviewer finds the class wrong, architect redoes it as substantive, then the z1 path. | none (agent integration) | Open: new in this proposal |
| z4 | Substantive change to an uncommitted requirement | Same ID back to draft with the previous text in the history, review, approval gate, approved, re-plan. | `req status`: approved, then draft, then approved | Open: new in this proposal |
| z5 | Product owner rejects a change at the approval gate | Architect restores the previous text or discards the draft; the requesting agent restarts with the binding answer; no re-plan. | `req status`: a rejected change goes from draft back to approved; a discarded new draft is never planned | Open: new in this proposal |
| z6 | Requirement review finds defects three times | Architect fixes after each round; third round without approval is a loop limit stop. | none (agent integration) | Open: new in this proposal |
| z7 | Quality pass | Reviewer checks every approved requirement, product owner selects findings, one change request to the architect, then the z1 or z2 path per change. | none (agent integration) | Open: new in this proposal |
| z8 | Story retired, so a requirement loses its last trace | Architect drafts the retirement, review, approval gate, retired; the planner removes it from the coverage table and retires the tasks that covered only that requirement. | `story retire`, `req status`, `task state` | Open: new in this proposal |
| z9 | Planner receives a requirement that is still draft | Planner refuses to plan from it and returns the ID to the architect as a change request; the review path runs first. | `req status`, `task add`, refused | Open: new in this proposal |
| z10 | Tester finds a substantive requirement problem while the task is verified; product owner applies and approves | Stop, architect change request mode, review, approval gate, re-plan sets the task from verified to planned with a new definition of done, Next work rule restarts it. | `answer record`, `req status`, `task update`, `task state`, `next` | Open: new in this proposal |
| z11 | Developer finds a problem in a requirement clause that another, done task covers | Same path; re-plan adds a rework task before the current task, which stays in progress; both tasks have uncommitted changes in the tree. | `req status`, `task add`, `task update`, `next` | Open: two tasks in progress at once |
| z12 | Developer finds an ambiguous requirement; architect classes the fix editorial | Stop, apply, review confirms the meaning is kept, `No requirement change` with the clarified text, developer restarts, task state unchanged, no re-plan. | `answer record` | Open: new in this proposal |

## Open items

- Loop round counters are not stored in `PLAN.md`, so a new session starts the count again.
- Agents never commit, so diffs can mix tasks; change summaries reduce but do not remove the attribution problem.
- The reviewer read-only rule and the developer and tester Bash use are enforced by instructions only.
- The shared component impact path has no data until requirements record their component.
- Scenario o and scenarios z1 to z12 have not been traced by an audit.
- A change request waiting at a stop is held only by the orchestrator; a session that ends at the stop loses it, and the agent must find the problem again.
- A rework task placed before an interrupted task leaves two tasks in progress, and their uncommitted changes share the working tree.
- The requirement lifecycle needs new modes that the agent files do not have yet: requirement review mode and quality pass mode for the reviewer, and approval mode for the architect.
- An approval gate for every substantive change adds product owner questions; batching all changes of one architect run into one gate keeps that to one question per run.
- The design is prose in seven prompts; a tested state script that owns `PLAN.md` would make the transition rules enforceable instead of audited.
