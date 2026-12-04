//! Edge cases of task state refusal messages and task isolation, written by the tester.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`: WFST-FR-00205 and WFST-FR-00206,
//! for WFST-STORY-00002-Criterion-2 and WFST-STORY-00002-Criterion-3.
//! The fixtures are independent of `tests/task_refusal_and_isolation.rs`.
//! State names are literal command-line words, not taken from `TaskState::name`.
//! Each test name starts with the requirement ID it verifies.
//! All data is synthetic.

mod cli_support;

use std::ffi::OsString;
use std::process::Command;

use cli_support::{App, approved_plan};

/// Adds a task of Story-1 in Inc-1 with the given dependencies.
fn add_task(app: &App, task: &str, depends_on: &[&str]) {
    let mut args = vec![
        "task",
        "add",
        "--id",
        task,
        "--story",
        "Story-1",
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
}

fn to(app: &App, task: &str, state: &str) {
    if state == "waiting" {
        app.change(&[
            "task",
            "state",
            "--id",
            task,
            "--to",
            state,
            "--reason",
            "synthetic wait",
        ]);
    } else {
        app.change(&["task", "state", "--id", task, "--to", state]);
    }
}

/// The id, state name, and wait reason of every task, read back from the state file.
fn snapshot(app: &App) -> Vec<(String, String, Option<String>)> {
    app.plan()
        .tasks()
        .iter()
        .map(|task| {
            (
                task.id.as_str().to_owned(),
                task.state.to_string(),
                task.wait_reason.as_ref().map(|reason| reason.to_string()),
            )
        })
        .collect()
}

fn without(
    tasks: Vec<(String, String, Option<String>)>,
    task: &str,
) -> Vec<(String, String, Option<String>)> {
    tasks.into_iter().filter(|(id, _, _)| id != task).collect()
}

fn state_of(app: &App, task: &str) -> String {
    snapshot(app)
        .into_iter()
        .find(|(id, _, _)| id == task)
        .unwrap()
        .1
}

/// Approved plan with Task-1 done, and Task-2, Task-12, Task-20, and Task-200 planned.
/// The IDs share the prefix `Task-2` or the suffix `2`, so a match by prefix or substring shows.
fn prefix_fixture(test: &str) -> App {
    let app = App::new(test);
    approved_plan(&app);
    for task in ["Task-2", "Task-12", "Task-20", "Task-200"] {
        add_task(&app, task, &[]);
    }
    for state in ["in-progress", "verified", "done"] {
        to(&app, "Task-1", state);
    }
    app
}

fn first_stderr_line(app: &App, args: &[&str]) -> String {
    let outcome = app.refused(args, 409);
    outcome.stderr.lines().next().unwrap().to_owned()
}

#[test]
fn wfst_fr_00205_refusal_names_the_requested_task_among_ids_sharing_a_prefix() {
    let app = prefix_fixture("edge_00205_prefix");
    for state in ["in-progress", "verified", "done"] {
        to(&app, "Task-20", state);
    }
    to(&app, "Task-200", "retired");
    let cases = [
        (
            "Task-20",
            "in-progress",
            "task Task-20 cannot change from done to in-progress",
        ),
        (
            "Task-200",
            "planned",
            "task Task-200 cannot change from retired to planned",
        ),
        (
            "Task-2",
            "done",
            "task Task-2 cannot change from planned to done",
        ),
        (
            "Task-12",
            "verified",
            "task Task-12 cannot change from planned to verified",
        ),
        (
            "Task-1",
            "retired",
            "task Task-1 cannot change from done to retired",
        ),
    ];
    for (task, requested, reason) in cases {
        let line = first_stderr_line(
            &app,
            &[
                "task",
                "state",
                "--id",
                task,
                "--to",
                requested,
                "--request",
                "Probe-1",
            ],
        );
        assert_eq!(
            line,
            format!("409 Conflict: {reason}"),
            "{task} -> {requested}"
        );
    }
}

/// A change that WFST-FR-00013 does not allow is refused under WFST-FR-00013
/// even when the wait reason flag is also wrong for the requested state.
#[test]
fn wfst_fr_00205_disallowed_change_with_wrong_wait_reason_still_names_task_and_states() {
    let app = prefix_fixture("edge_00205_reason");
    to(&app, "Task-12", "retired");
    let cases: [(&[&str], &str); 4] = [
        (
            &["task", "state", "--id", "Task-1", "--to", "waiting"],
            "task Task-1 cannot change from done to waiting",
        ),
        (
            &[
                "task", "state", "--id", "Task-1", "--to", "planned", "--reason", "x",
            ],
            "task Task-1 cannot change from done to planned",
        ),
        (
            &[
                "task", "state", "--id", "Task-12", "--to", "waiting", "--reason", "x",
            ],
            "task Task-12 cannot change from retired to waiting",
        ),
        (
            &[
                "task", "state", "--id", "Task-2", "--to", "verified", "--reason", "x",
            ],
            "task Task-2 cannot change from planned to verified",
        ),
    ];
    for (args, reason) in cases {
        let mut args = args.to_vec();
        args.extend(["--request", "Probe-2"]);
        assert_eq!(
            first_stderr_line(&app, &args),
            format!("409 Conflict: {reason}"),
            "{args:?}"
        );
    }
}

/// The real binary prints the message as the first line of standard error, with exit status 4.
#[test]
fn wfst_fr_00205_binary_refusal_names_task_current_and_requested_state() {
    let app = prefix_fixture("edge_00205_binary");
    let before = app.state_text();
    let mut args: Vec<OsString> = [
        "task",
        "state",
        "--id",
        "Task-1",
        "--to",
        "in-progress",
        "--request",
        "Probe-3",
        "--by",
        "orchestrator",
        "--app",
    ]
    .map(OsString::from)
    .to_vec();
    args.push(app.path().into_os_string());
    let output = Command::new(env!("CARGO_BIN_EXE_planstatemachine"))
        .args(&args)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(4));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(
        stderr.lines().next().unwrap(),
        "409 Conflict: task Task-1 cannot change from done to in-progress"
    );
    assert_eq!(app.state_text(), before);
}

/// A malformed task ID or state is refused as malformed input,
/// so injected text never forges a refusal line about another task.
#[test]
fn wfst_fr_00205_injected_task_id_or_state_cannot_forge_a_refusal_line() {
    let app = prefix_fixture("edge_00205_injection");
    let forged = "409 Conflict: task Task-12 cannot change from planned to done";
    let ids = [
        format!("Task-2\n{forged}"),
        "Task-2; rm -rf docs".to_owned(),
        "../Task-2".to_owned(),
        "<script>alert(1)</script>".to_owned(),
        "Task-2' OR '1'='1".to_owned(),
    ];
    for task in &ids {
        let args = [
            "task",
            "state",
            "--id",
            task,
            "--to",
            "done",
            "--request",
            "Probe-4",
        ];
        let outcome = app.run(&args);
        assert_eq!(outcome.exit, 4, "{task:?}: {}", outcome.stderr);
        assert!(
            !outcome.stderr.lines().any(|line| line == forged),
            "{task:?}: {}",
            outcome.stderr
        );
        assert!(
            !outcome.stderr.starts_with("409 "),
            "{task:?}: {}",
            outcome.stderr
        );
    }
    let requested = format!("done\n{forged}");
    let args = [
        "task",
        "state",
        "--id",
        "Task-2",
        "--to",
        &requested,
        "--request",
        "Probe-5",
    ];
    let outcome = app.run(&args);
    assert_eq!(outcome.exit, 4, "{}", outcome.stderr);
    assert!(
        !outcome.stderr.lines().any(|line| line == forged),
        "{}",
        outcome.stderr
    );
    assert!(app.root.join("app/docs").is_dir());
}

#[test]
fn wfst_fr_00206_change_leaves_tasks_with_ids_sharing_a_prefix_unchanged() {
    let paths: [&[&str]; 6] = [
        &["in-progress"],
        &["in-progress", "verified"],
        &["in-progress", "verified", "done"],
        &["waiting"],
        &["waiting", "planned"],
        &["retired"],
    ];
    for path in paths {
        let app = prefix_fixture("edge_00206_prefix");
        let others = without(snapshot(&app), "Task-2");
        for state in path {
            to(&app, "Task-2", state);
            assert_eq!(state_of(&app, "Task-2"), *state);
            assert_eq!(
                without(snapshot(&app), "Task-2"),
                others,
                "{path:?} at {state}"
            );
        }
    }
}

/// Retiring a task removes it from the dependencies of others, WFST-FR-00018,
/// but the dependents keep their states.
#[test]
fn wfst_fr_00206_retiring_a_dependency_keeps_the_state_of_every_dependent() {
    let app = App::new("edge_00206_dependents");
    approved_plan(&app);
    add_task(&app, "Task-2", &[]);
    add_task(&app, "Task-3", &["Task-2"]);
    add_task(&app, "Task-4", &["Task-2"]);
    add_task(&app, "Task-5", &["Task-2", "Task-1"]);
    to(&app, "Task-4", "waiting");
    to(&app, "Task-5", "retired");
    to(&app, "Task-2", "in-progress");
    let others = without(snapshot(&app), "Task-2");
    to(&app, "Task-2", "retired");
    assert_eq!(state_of(&app, "Task-2"), "retired");
    assert_eq!(without(snapshot(&app), "Task-2"), others);
}

/// A refused change, under any rule, leaves every task unchanged in the state file.
#[test]
fn wfst_fr_00206_change_refused_under_other_rules_leaves_every_task_unchanged() {
    let app = App::new("edge_00206_refused");
    approved_plan(&app);
    add_task(&app, "Task-2", &["Task-1"]);
    add_task(&app, "Task-3", &[]);
    to(&app, "Task-3", "waiting");
    let refusals: [(&[&str], u16); 5] = [
        // WFST-FR-00014: the dependency Task-1 is not done.
        (
            &["task", "state", "--id", "Task-2", "--to", "in-progress"],
            409,
        ),
        // WFST-FR-00016: no wait reason.
        (&["task", "state", "--id", "Task-2", "--to", "waiting"], 409),
        // WFST-FR-00023: wait reason for a target that is not waiting.
        (
            &[
                "task", "state", "--id", "Task-2", "--to", "retired", "--reason", "x",
            ],
            409,
        ),
        // Unknown task.
        (&["task", "state", "--id", "Task-9", "--to", "retired"], 404),
        // WFST-FR-00135: two changed files, one summary.
        (
            &[
                "task",
                "state",
                "--id",
                "Task-1",
                "--to",
                "in-progress",
                "--changed-file",
                "a.rs",
                "--changed-file",
                "b.rs",
                "--summary",
                "s",
            ],
            400,
        ),
    ];
    for (args, status) in refusals {
        let mut args = args.to_vec();
        args.extend(["--request", "Probe-6"]);
        let before = snapshot(&app);
        app.refused(&args, status);
        assert_eq!(snapshot(&app), before, "{args:?}");
    }
}

/// WFST-FR-00015: without a plan approval, the refusal leaves every task unchanged.
#[test]
fn wfst_fr_00206_change_refused_without_plan_approval_leaves_every_task_unchanged() {
    let app = App::new("edge_00206_unapproved");
    app.change(&["story", "add", "--id", "Story-1", "--increment", "Inc-1"]);
    add_task(&app, "Task-1", &[]);
    add_task(&app, "Task-2", &[]);
    to(&app, "Task-2", "waiting");
    let before = snapshot(&app);
    app.refused(
        &[
            "task",
            "state",
            "--id",
            "Task-1",
            "--to",
            "in-progress",
            "--request",
            "Probe-7",
        ],
        409,
    );
    assert_eq!(snapshot(&app), before);
}

/// A repeated command with a used request ID does not revert or change another task.
#[test]
fn wfst_fr_00206_replayed_change_leaves_every_other_task_unchanged() {
    let app = prefix_fixture("edge_00206_replay");
    let first = [
        "task",
        "state",
        "--id",
        "Task-2",
        "--to",
        "in-progress",
        "--request",
        "Replay-1",
    ];
    let output = app.ok(&first);
    to(&app, "Task-20", "waiting");
    to(&app, "Task-2", "verified");
    let before = snapshot(&app);
    assert_eq!(app.ok(&first), output);
    assert_eq!(snapshot(&app), before);
    assert_eq!(state_of(&app, "Task-2"), "verified");
    assert_eq!(state_of(&app, "Task-20"), "waiting");
}
