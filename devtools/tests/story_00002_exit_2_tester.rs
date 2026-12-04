//! Re-check of WFST-AR-00162 and WFST-AR-00164 for WFST-STORY-00002, by the tester.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`: WFST-AR-00162, WFST-AR-00164,
//! and WFST-AR-00174, for the task commands of WFST-STORY-00002:
//! `task add` and `task state`, including the refusal commands of Criterion-5 for contrast.
//! The exit status 2 tests of `tests/command_line.rs` cover `story add`, `finding record`,
//! and `acceptance record` only.
//! Each test runs in process, so the test can hold the lock during the permission change.
//! A run that cannot make the directory sync fail fails the test, WFST-AR-00164.
//! Each test name starts with the requirement ID it verifies.
//! All data is synthetic.

mod cli_support;

use std::fs;

use cli_support::{App, approved_plan, run_with_failed_sync};
use devtools::cli::Outcome;

fn task_state(id: &str, to: &str, request: &str) -> Vec<String> {
    [
        "task",
        "state",
        "--id",
        id,
        "--to",
        to,
        "--request",
        request,
        "--by",
        "orchestrator",
    ]
    .map(String::from)
    .to_vec()
}

fn as_strs(args: &[String]) -> Vec<&str> {
    args.iter().map(String::as_str).collect()
}

/// Approved plan with Task-1 and Task-2 of Story-1, Task-2 independent of Task-1.
fn two_tasks(app: &App) {
    approved_plan(app);
    app.change(&[
        "task",
        "add",
        "--id",
        "Task-2",
        "--story",
        "Story-1",
        "--kind",
        "story",
        "--increment",
        "Inc-1",
        "--done-when",
        "Criterion-1",
    ]);
}

fn assert_exit_2(outcome: &Outcome) {
    assert_eq!(outcome.exit, 2, "{}", outcome.stderr);
    let first = outcome.stderr.lines().next().unwrap_or_default();
    assert!(first.starts_with("202 Accepted: "), "{first}");
    assert!(
        first.contains("sync"),
        "the failed write is not named: {first}"
    );
}

/// WFST-AR-00162, WFST-STORY-00002-Criterion-1 and Criterion-3:
/// an allowed `task state` whose directory sync fails exits with status 2,
/// writes the same standard output as with all writes successful,
/// saves the new task state, and leaves the other task unchanged.
#[test]
fn wfst_ar_00162_task_state_failed_sync_exit_2() {
    let change = task_state("Task-1", "in-progress", "Request-1");

    let twin = App::new("story2_exit2_state_twin");
    two_tasks(&twin);
    let expected = twin.ok(&as_strs(&change));

    let app = App::new("story2_exit2_state");
    two_tasks(&app);
    let outcome = run_with_failed_sync(&app, &as_strs(&change));
    assert_exit_2(&outcome);
    assert_eq!(outcome.stdout, expected);
    assert_eq!(app.state_text(), twin.state_text());
    let show = app.ok(&["task", "show", "--id", "Task-1"]);
    assert!(show.contains("State: in-progress\n"), "{show}");
    let other = app.ok(&["task", "show", "--id", "Task-2"]);
    assert!(other.contains("State: planned\n"), "{other}");
    // WFST-STORY-00002-Criterion-6: the replay applies nothing twice and repairs the report.
    fs::write(app.report(), "# Stale report\n").unwrap();
    assert_eq!(app.ok(&as_strs(&change)), expected);
    assert_eq!(app.state_text(), twin.state_text());
    app.assert_report_current();
}

/// WFST-AR-00162: `task add` whose directory sync fails exits with status 2
/// and saves the new task.
#[test]
fn wfst_ar_00162_task_add_failed_sync_exit_2() {
    let add = [
        "task",
        "add",
        "--id",
        "Task-3",
        "--story",
        "Story-1",
        "--kind",
        "story",
        "--increment",
        "Inc-1",
        "--done-when",
        "Criterion-2",
        "--request",
        "Request-1",
        "--by",
        "planner",
    ];
    let twin = App::new("story2_exit2_add_twin");
    approved_plan(&twin);
    let expected = twin.ok(&add);

    let app = App::new("story2_exit2_add");
    approved_plan(&app);
    let outcome = run_with_failed_sync(&app, &add);
    assert_exit_2(&outcome);
    assert_eq!(outcome.stdout, expected);
    assert_eq!(app.state_text(), twin.state_text());
    let show = app.ok(&["task", "show", "--id", "Task-3"]);
    assert!(show.contains("State: planned\n"), "{show}");
}

/// WFST-AR-00162 with WFST-STORY-00002-Criterion-5:
/// a disallowed `task state` is refused with status 4 even when the directory sync
/// would fail, so status 2 never hides a refusal, and the state stays unchanged.
#[test]
fn wfst_ar_00162_refused_task_state_is_not_exit_2() {
    let app = App::new("story2_exit2_refused");
    two_tasks(&app);
    let before = app.state_text();
    let refused = task_state("Task-1", "done", "Request-1");
    let outcome = run_with_failed_sync(&app, &as_strs(&refused));
    assert_eq!(outcome.exit, 4, "{}", outcome.stderr);
    assert!(
        outcome.stderr.starts_with("409 Conflict: "),
        "{}",
        outcome.stderr
    );
    assert_eq!(app.state_text(), before);
}
