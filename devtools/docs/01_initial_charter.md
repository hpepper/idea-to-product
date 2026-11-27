# Workflow State Tool Charter

- Project name: Workflow state tool, the `planstatemachine` binary of the `devtools` crate.
- Expected gain: The agent workflow follows one tested state machine instead of rules spread over seven agent prompts.
- Vision statement:
  - Agents ask the tool which state changes are allowed and what work comes next, instead of deriving the answer from prose.
  - Every rule of the workflow state machine is enforced in code and proven by an automated test.
  - A person and an agent read the same current state of a plan from one generated report.
- Project type: Internal developer tool.
- Product owner: The repository maintainer.
- Start date: 2026-11-27.
- Completion date: Not set.

## Mission Statement

For the agents of the idea-to-product workflow, and for the product owner who directs them, the workflow state tool keeps the state of each application plan and enforces the workflow state machine.
Unlike the current prose rules in the agent prompts, the tool refuses every state change the state machine does not allow, and its behavior is proven by automated tests.

## Introduction

### Vocabulary

- Agent workflow: The chain of business-analyst, architect, planner, developer, tester, and reviewer agents, routed by the orchestrator agent.
- Application: A sub-application of the repository with its own `docs` directory, for example `gui_editor`.
- Product owner: The user who directs the agent workflow and answers its questions.
- Scenario: A path through the agent workflow listed in the scenario table of the state machine draft.
- State machine draft: [proposed_statemachine_draft.md](proposed_statemachine_draft.md).

## Product

A command-line tool, built as the `planstatemachine` binary of the `devtools` crate in this repository.
The tool stores the workflow state of one application, applies the commands that agents send, refuses the commands the state machine does not allow, and answers which work comes next.

The tool holds state for four kinds of item, each with its own state machine:

- Task, for example T-1: planned, in progress, verified, waiting, done, or retired.
- Story: planned, in progress, waiting, ready for acceptance, done, deferred, or retired.
- Increment: done or not done.
- Requirement: draft, approved, superseded, or retired.

Each item is an instance of the state machine of its kind.
For example, T-1 and T-10 are two instances of the task state machine; T-1 can be done while T-10 is in progress.

If all tasks in a story are finished then the state instance for the story of those tasks will be moved to 'ready for acceptance' state

Task and requirement states are set by commands.
Story and increment states follow automatically from the task states.

## Business Opportunity

- Four audits of the agent prompts found 27, 29, 19, and 27 defects in the handling of workflow state.
- Each batch of prompt fixes closed its target defects and opened about as many new ones.
- The defects cluster in order of operations, persisted state, stable identifiers, and restart safety, which code enforces reliably and prose does not.

## Project Description

- Store task, story, increment, requirement, decision, and question state of one application.
- Apply task state transitions and refuse the transitions the state machine does not allow.
- Derive story, increment, and requirement coverage state.
- Answer the next work of a plan, with the gate lines the workflow needs.
- Record product owner answers and pending questions, and answer which recorded answer settles an item.
- Generate a human-readable status report after every change.
- Prove every scenario of the state machine draft with an automated test.

## Project scope

- In scope:
  - The `planstatemachine` binary of the `devtools` crate.
  - The state file and the generated status report of each application.
  - Automated tests for the state machine and every scenario of the state machine draft.
  - The changes to the agent definitions that make the agents use the tool.
  - Moving the existing `gui_editor` plan into the tool.
- Out of scope:
  - Writing plan content such as the MVP scope, increments, or risks; the planner agent keeps writing them.
  - Reading or writing `USER_STORIES.md`, `REQUIREMENTS.md`, or source code.
  - Running agents, relaying questions, or talking to the product owner.
  - Git operations.
  - Any user interface other than the command line.

## Project Objective

| Objective | Baseline | Goal | Units |
| --- | --- | --- | --- |
| O1 State machine rules enforced by code | 0 | 100 | % of task, story, and requirement transitions |
| O2 Scenarios proven by automated tests | 0 | 100 | % of scenarios in the state machine draft |
| O3 State that survives a restart or a new session | Partial, in prose files | Complete | Coverage of the persisted data list |
| O4 Agent runs spent only on recording a task state change | 1 | 0 | Planner runs per task state change |
| O5 Defects in workflow state handling found by an audit | 27 | 0 | Defects per audit |

## Business Fit

- Purpose of doing this project: give the agent workflow one enforceable state machine.
- What is the motivation for doing this project now: four prompt-only fix rounds did not reduce the number of state handling defects.
- What are the consequences of not doing this project now: the workflow keeps stopping, looping, or losing state, and every change to the prompts needs a manual audit.
- Is the project aligned with other business initiatives: yes; the repository allows only Rust and Bash in committed files, and the tool is written in Rust.
- What will be the impact on other business units and employees: the planner and orchestrator prompts shrink; the other agents read state through the tool or its report.

## Risks

- The tool and the agent prompts disagree about a rule; mitigation: the prompts name the tool commands and leave the rules to the tool.
- Moving the existing `gui_editor` plan into the tool loses a decision; mitigation: the planner reviews the moved state with the product owner before work continues.
- The tool becomes a second place where the workflow is designed; mitigation: the state machine draft stays the single design source, and every rule has a scenario test.

## Support Required

- Product owner review of this charter, the requirements, and the state machine draft.
- Product owner answers to the open questions listed in the state machine draft.
