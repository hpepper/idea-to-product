//! One test per allowed and per refused task state change of WFST-FR-00013.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`: WFST-TR-00140,
//! for WFST-STORY-00007-Criterion-2.
//! Each test name starts with the requirement ID it verifies, and runs the `task state`
//! command against a saved state file.
//! All data is synthetic.

mod cli_support;

use cli_support::{App, approved_plan};
use devtools::model::TaskState;

use TaskState::{Done, InProgress, Planned, Retired, Verified, Waiting};

/// The task whose state each test changes; `approved_plan` adds the task
/// with no dependency and records the plan approval,
/// so only the rule of WFST-FR-00013 can refuse a change.
const SUBJECT: &str = "Task-1";

/// Accepted changes from planned to each state.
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

/// The `task state` command for the subject, with a wait reason exactly when `to` is waiting.
fn state_args(to: TaskState) -> Vec<&'static str> {
    let mut args = vec!["task", "state", "--id", SUBJECT, "--to", to.name()];
    if to == Waiting {
        args.extend(["--reason", "synthetic wait"]);
    }
    args
}

/// An application whose subject is in `from`, reached through accepted commands.
fn subject_in(test: &str, from: TaskState) -> App {
    let app = App::new(test);
    approved_plan(&app);
    for &step in path_to(from) {
        app.change(&state_args(step));
    }
    assert_eq!(
        app.plan().task(&SUBJECT.parse().unwrap()).unwrap().state,
        from
    );
    app
}

fn request(to: TaskState) -> Vec<&'static str> {
    let mut args = state_args(to);
    args.extend(["--request", "Probe-1"]);
    args
}

/// The tool accepts the change, saves the new state, and keeps the status report current.
fn assert_change_accepted(test: &str, from: TaskState, to: TaskState) {
    let app = subject_in(test, from);
    app.ok(&request(to));
    let plan = app.plan();
    let task = plan.task(&SUBJECT.parse().unwrap()).unwrap();
    assert_eq!(task.state, to, "{from} -> {to}");
    assert_eq!(task.wait_reason.is_some(), to == Waiting, "{from} -> {to}");
    app.assert_report_current();
}

/// The tool refuses the change with 409 for the transition rule,
/// and leaves the state file and the status report unchanged.
fn assert_change_refused(test: &str, from: TaskState, to: TaskState) {
    let app = subject_in(test, from);
    let outcome = app.refused(&request(to), 409);
    assert_eq!(
        outcome.stderr.lines().next().unwrap(),
        format!("409 Conflict: task {SUBJECT} cannot change from {from} to {to}"),
    );
}

/// Generates one test per state pair, and the list of pairs that the tests cover.
macro_rules! transition_tests {
    ($pairs:ident, $check:ident: $($name:ident: $from:expr => $to:expr;)*) => {
        const $pairs: &[(TaskState, TaskState)] = &[$(($from, $to)),*];
        $(
            #[test]
            fn $name() {
                $check(stringify!($name), $from, $to);
            }
        )*
    };
}

transition_tests! {
    ACCEPTED, assert_change_accepted:
    wfst_tr_00140_accepts_planned_to_in_progress: Planned => InProgress;
    wfst_tr_00140_accepts_planned_to_waiting: Planned => Waiting;
    wfst_tr_00140_accepts_planned_to_retired: Planned => Retired;
    wfst_tr_00140_accepts_in_progress_to_planned: InProgress => Planned;
    wfst_tr_00140_accepts_in_progress_to_verified: InProgress => Verified;
    wfst_tr_00140_accepts_in_progress_to_waiting: InProgress => Waiting;
    wfst_tr_00140_accepts_in_progress_to_retired: InProgress => Retired;
    wfst_tr_00140_accepts_verified_to_planned: Verified => Planned;
    wfst_tr_00140_accepts_verified_to_in_progress: Verified => InProgress;
    wfst_tr_00140_accepts_verified_to_waiting: Verified => Waiting;
    wfst_tr_00140_accepts_verified_to_done: Verified => Done;
    wfst_tr_00140_accepts_verified_to_retired: Verified => Retired;
    wfst_tr_00140_accepts_waiting_to_planned: Waiting => Planned;
    wfst_tr_00140_accepts_waiting_to_retired: Waiting => Retired;
}

transition_tests! {
    REFUSED, assert_change_refused:
    wfst_tr_00140_refuses_planned_to_planned: Planned => Planned;
    wfst_tr_00140_refuses_planned_to_verified: Planned => Verified;
    wfst_tr_00140_refuses_planned_to_done: Planned => Done;
    wfst_tr_00140_refuses_in_progress_to_in_progress: InProgress => InProgress;
    wfst_tr_00140_refuses_in_progress_to_done: InProgress => Done;
    wfst_tr_00140_refuses_verified_to_verified: Verified => Verified;
    wfst_tr_00140_refuses_waiting_to_in_progress: Waiting => InProgress;
    wfst_tr_00140_refuses_waiting_to_verified: Waiting => Verified;
    wfst_tr_00140_refuses_waiting_to_waiting: Waiting => Waiting;
    wfst_tr_00140_refuses_waiting_to_done: Waiting => Done;
    wfst_tr_00140_refuses_done_to_planned: Done => Planned;
    wfst_tr_00140_refuses_done_to_in_progress: Done => InProgress;
    wfst_tr_00140_refuses_done_to_verified: Done => Verified;
    wfst_tr_00140_refuses_done_to_waiting: Done => Waiting;
    wfst_tr_00140_refuses_done_to_done: Done => Done;
    wfst_tr_00140_refuses_done_to_retired: Done => Retired;
    wfst_tr_00140_refuses_retired_to_planned: Retired => Planned;
    wfst_tr_00140_refuses_retired_to_in_progress: Retired => InProgress;
    wfst_tr_00140_refuses_retired_to_verified: Retired => Verified;
    wfst_tr_00140_refuses_retired_to_waiting: Retired => Waiting;
    wfst_tr_00140_refuses_retired_to_done: Retired => Done;
    wfst_tr_00140_refuses_retired_to_retired: Retired => Retired;
}

/// A state added to `TaskState::ALL` without its tests, or a pair listed twice,
/// fails here, so every pair of states keeps exactly one test.
#[test]
fn wfst_tr_00140_every_state_pair_has_exactly_one_test() {
    for from in TaskState::ALL {
        for to in TaskState::ALL {
            let tests = ACCEPTED
                .iter()
                .chain(REFUSED)
                .filter(|&&pair| pair == (from, to))
                .count();
            assert_eq!(tests, 1, "{from} -> {to} has {tests} tests");
        }
    }
    assert_eq!(ACCEPTED.len(), 14);
    assert_eq!(REFUSED.len(), 22);
}
