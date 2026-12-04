//! Refusal messages of task state changes, and task isolation on each accepted change.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`: WFST-FR-00205 and WFST-FR-00206,
//! for WFST-STORY-00002-Criterion-2 and WFST-STORY-00002-Criterion-3.
//! Each test name starts with the requirement ID it verifies.
//! All data is synthetic.

mod cli_support;

use std::fmt::Debug;
use std::str::FromStr;

use cli_support::{App, approved_plan};
use devtools::id::{TaskId, Text};
use devtools::model::{Answer, TaskKind, TaskState};
use devtools::plan::{NewStory, NewTask, Plan};

use TaskState::{Done, InProgress, Planned, Retired, Verified, Waiting};

/// The task whose state each test changes; the other tasks are bystanders.
const SUBJECT: &str = "Task-2";

fn id<T: FromStr>(value: &str) -> T
where
    T::Err: Debug,
{
    value.parse().unwrap()
}

/// The allowed changes, transcribed from the text of WFST-FR-00013,
/// independently of `TaskState::can_change_to`.
fn allowed_by_requirement(from: TaskState, to: TaskState) -> bool {
    let listed = [
        (Planned, InProgress),
        (InProgress, Verified),
        (Verified, Done),
        (Verified, InProgress),
        (Planned, Waiting),
        (InProgress, Waiting),
        (Verified, Waiting),
        (Waiting, Planned),
        (InProgress, Planned),
        (Verified, Planned),
    ];
    listed.contains(&(from, to)) || (to == Retired && !matches!(from, Done | Retired))
}

/// Path of accepted changes from planned to each state.
fn path_to(state: TaskState) -> &'static [TaskState] {
    match state {
        Planned => &[],
        InProgress => &[InProgress],
        Verified => &[InProgress, Verified],
        Done => &[InProgress, Verified, Done],
        Waiting => &[Waiting],
        Retired => &[Retired],
    }
}

/// Every pair of states, as (current, requested).
fn all_pairs() -> impl Iterator<Item = (TaskState, TaskState)> {
    TaskState::ALL
        .into_iter()
        .flat_map(|from| TaskState::ALL.into_iter().map(move |to| (from, to)))
}

/// The id, state, and wait reason of every task except the subject.
fn bystanders(plan: &Plan) -> Vec<(TaskId, TaskState, Option<Text>)> {
    plan.tasks()
        .iter()
        .filter(|task| task.id.as_str() != SUBJECT)
        .map(|task| (task.id.clone(), task.state, task.wait_reason.clone()))
        .collect()
}

fn state_of(plan: &Plan, task: &str) -> TaskState {
    plan.task(&id(task)).unwrap().state
}

/// The bystanders of the fixture, each with the state it is brought to.
/// Task-1 is a done dependency of the subject, and Task-3 depends on the subject,
/// so a change to the subject has neighbours on both sides of the dependency graph.
/// The states are reached in this order, so the waiting bystander gets its wait reason
/// after the retirement of Task-6; a retirement that cleared other wait reasons would show.
const BYSTANDERS: [(&str, &str, &[&str], TaskState); 7] = [
    ("Task-1", "Story-2", &[], Done),
    ("Task-3", "Story-1", &[SUBJECT], Planned),
    ("Task-4", "Story-1", &[], InProgress),
    ("Task-5", "Story-2", &[], Verified),
    ("Task-6", "Story-1", &[], Retired),
    ("Task-7", "Story-2", &[], Waiting),
    ("Task-8", "Story-2", &[], Planned),
];

mod library {
    use super::*;

    fn new_task(task: &str, story: &str, depends_on: &[&str]) -> NewTask {
        NewTask {
            id: id(task),
            story: id(story),
            kind: TaskKind::Story,
            increment: id("MVP"),
            depends_on: depends_on.iter().map(|dep| id(dep)).collect(),
            definition_of_done: vec![id("Criterion-1")],
            covers: Vec::new(),
        }
    }

    fn change(
        plan: &mut Plan,
        task: &str,
        to: TaskState,
    ) -> Result<(), devtools::refusal::Refusal> {
        let wait_reason = (to == Waiting).then(|| id("synthetic wait"));
        plan.change_task_state(&id(task), to, wait_reason)
    }

    /// Approved plan with the subject in `from` and every bystander in its own state.
    pub(super) fn fixture(from: TaskState) -> Plan {
        let mut plan = Plan::default();
        for story in ["Story-1", "Story-2"] {
            plan.add_story(NewStory {
                id: id(story),
                increment: id("MVP"),
                depends_on: Vec::new(),
            })
            .unwrap();
        }
        let (first, rest) = BYSTANDERS.split_first().unwrap();
        plan.add_task(new_task(first.0, first.1, first.2)).unwrap();
        plan.add_task(new_task(SUBJECT, "Story-1", &[first.0]))
            .unwrap();
        for (task, story, depends_on, _) in rest {
            plan.add_task(new_task(task, story, depends_on)).unwrap();
        }
        plan.record_answer(Answer {
            date: id("2026-11-29"),
            agent: id("orchestrator"),
            question: id("Approve the plan?"),
            answer: id("Approved."),
            item_key: id("plan"),
            question_id: None,
            approves_plan: true,
        })
        .unwrap();
        for (task, _, _, state) in BYSTANDERS {
            for &step in path_to(state) {
                change(&mut plan, task, step).unwrap();
            }
        }
        for &step in path_to(from) {
            change(&mut plan, SUBJECT, step).unwrap();
        }
        plan
    }

    pub(super) fn apply(plan: &mut Plan, to: TaskState) -> Result<(), devtools::refusal::Refusal> {
        change(plan, SUBJECT, to)
    }
}

mod command_line {
    use super::*;

    fn state_args(task: &str, to: TaskState) -> Vec<String> {
        let mut args: Vec<String> = ["task", "state", "--id", task, "--to", to.name()]
            .map(String::from)
            .to_vec();
        if to == Waiting {
            args.extend(["--reason".to_owned(), "synthetic wait".to_owned()]);
        }
        args
    }

    pub(super) fn change(app: &App, task: &str, to: TaskState) {
        let args = state_args(task, to);
        app.change(&args.iter().map(String::as_str).collect::<Vec<_>>());
    }

    /// The command that requests `to` for the subject, with a fixed request ID.
    pub(super) fn request(to: TaskState) -> Vec<String> {
        let mut args = state_args(SUBJECT, to);
        args.extend(["--request".to_owned(), "Probe-1".to_owned()]);
        args
    }

    /// The fixture of `library::fixture`, built through commands and saved in the state file.
    /// `approved_plan` adds Task-1 in Story-1, which plays the done bystander.
    pub(super) fn fixture(test: &str, from: TaskState) -> App {
        let app = App::new(test);
        approved_plan(&app);
        app.change(&["story", "add", "--id", "Story-2", "--increment", "Inc-1"]);
        let add = |task: &str, story: &str, depends_on: &[&str]| {
            let mut args = vec![
                "task",
                "add",
                "--id",
                task,
                "--story",
                story,
                "--kind",
                "story",
                "--increment",
                "Inc-1",
                "--done-when",
                "Criterion-1",
            ];
            for dependency in depends_on {
                args.extend(["--depends", dependency]);
            }
            app.change(&args);
        };
        add(SUBJECT, "Story-1", &["Task-1"]);
        for (task, story, depends_on, _) in &BYSTANDERS[1..] {
            add(task, story, depends_on);
        }
        for (task, _, _, state) in BYSTANDERS {
            for &step in path_to(state) {
                change(&app, task, step);
            }
        }
        for &step in path_to(from) {
            change(&app, SUBJECT, step);
        }
        app
    }
}

#[test]
fn wfst_fr_00205_fixture_brings_every_task_to_its_state() {
    for from in TaskState::ALL {
        let plan = library::fixture(from);
        assert_eq!(state_of(&plan, SUBJECT), from);
        for (task, _, _, state) in BYSTANDERS {
            let stored = plan.task(&id(task)).unwrap();
            assert_eq!(stored.state, state, "{task}");
            assert_eq!(stored.wait_reason.is_some(), state == Waiting, "{task}");
        }
    }
}

#[test]
fn wfst_fr_00205_each_refused_change_names_task_current_and_requested_state() {
    let mut refused = 0;
    for (from, to) in all_pairs().filter(|&(from, to)| !allowed_by_requirement(from, to)) {
        let mut plan = library::fixture(from);
        let before = plan.clone();
        let refusal = library::apply(&mut plan, to).expect_err("change must be refused");
        assert_eq!(plan, before, "{from} -> {to} changed the plan");
        assert_eq!(
            refusal.to_string(),
            format!("task {SUBJECT} cannot change from {from} to {to}"),
            "{from} -> {to}"
        );
        refused += 1;
    }
    // 36 pairs minus the 14 allowed ones of WFST-FR-00013.
    assert_eq!(refused, 22);
}

/// The message reaches the agent as the first line of standard error,
/// and the refusal leaves the state file and the status report unchanged.
#[test]
fn wfst_fr_00205_command_line_refusal_names_task_current_and_requested_state() {
    for from in TaskState::ALL {
        let app = command_line::fixture("fr_00205_refusal", from);
        for to in TaskState::ALL
            .into_iter()
            .filter(|&to| !allowed_by_requirement(from, to))
        {
            let args = command_line::request(to);
            let args: Vec<&str> = args.iter().map(String::as_str).collect();
            let outcome = app.refused(&args, 409);
            assert_eq!(
                outcome.stderr.lines().next().unwrap(),
                format!("409 Conflict: task {SUBJECT} cannot change from {from} to {to}"),
                "{from} -> {to}"
            );
        }
    }
}

#[test]
fn wfst_fr_00206_each_accepted_change_leaves_every_other_task_unchanged() {
    let mut accepted = 0;
    for (from, to) in all_pairs().filter(|&(from, to)| allowed_by_requirement(from, to)) {
        let mut plan = library::fixture(from);
        let before = bystanders(&plan);
        library::apply(&mut plan, to).unwrap_or_else(|refusal| panic!("{from} -> {to}: {refusal}"));
        assert_eq!(state_of(&plan, SUBJECT), to, "{from} -> {to}");
        assert_eq!(bystanders(&plan), before, "{from} -> {to}");
        accepted += 1;
    }
    assert_eq!(accepted, 14);
}

/// The saved state file, read back after each accepted command, shows the same isolation.
#[test]
fn wfst_fr_00206_command_line_change_leaves_every_other_task_unchanged_in_the_state_file() {
    for (from, to) in all_pairs().filter(|&(from, to)| allowed_by_requirement(from, to)) {
        let app = command_line::fixture("fr_00206_isolation", from);
        let before = bystanders(&app.plan());
        let args = command_line::request(to);
        app.ok(&args.iter().map(String::as_str).collect::<Vec<_>>());
        let after = app.plan();
        assert_eq!(state_of(&after, SUBJECT), to, "{from} -> {to}");
        assert_eq!(bystanders(&after), before, "{from} -> {to}");
    }
}
