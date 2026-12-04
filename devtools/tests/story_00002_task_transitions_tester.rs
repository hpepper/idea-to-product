//! Tester cases of Task-5 for WFST-STORY-00002: task transitions and refusals.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`: the task rules, command line rules,
//! request ID rules, and caller rules that the story names,
//! for WFST-STORY-00002-Criterion-1, Criterion-2, and Criterion-4 to Criterion-8.
//! The fixtures are independent of the developer tests.
//! State names are literal command-line words, taken from WFST-FR-00013 as written.
//! Each test name starts with the requirement ID or criterion it verifies.
//! Every process runs inside its test directory, so no command can reach the repository.
//! All data is synthetic.

mod cli_support;

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use cli_support::{App, approved_plan, tree};

const STATES: [&str; 6] = [
    "planned",
    "in-progress",
    "verified",
    "waiting",
    "done",
    "retired",
];

/// The task state changes that WFST-FR-00013 lists, written out pair by pair.
const ALLOWED: [(&str, &str); 14] = [
    ("planned", "in-progress"),
    ("in-progress", "verified"),
    ("verified", "done"),
    ("verified", "in-progress"),
    ("planned", "waiting"),
    ("in-progress", "waiting"),
    ("verified", "waiting"),
    ("waiting", "planned"),
    ("in-progress", "planned"),
    ("verified", "planned"),
    ("planned", "retired"),
    ("in-progress", "retired"),
    ("verified", "retired"),
    ("waiting", "retired"),
];

/// Runs the real binary in the test directory, with exactly the given arguments.
fn raw(cwd: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_planstatemachine"))
        .current_dir(cwd)
        .args(args)
        .output()
        .unwrap()
}

/// Runs the real binary with `--app` appended.
fn bin(app: &App, args: &[&str]) -> Output {
    let app_arg = app.app_arg();
    let mut all = args.to_vec();
    all.extend(["--app", &app_arg]);
    raw(&app.root, &all)
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// A snapshot of every file below the test directory with its content.
fn snapshot(app: &App) -> Vec<(String, Option<Vec<u8>>)> {
    tree(&app.root)
        .into_iter()
        .map(|entry| {
            let content = fs::read(app.root.join(&entry)).ok();
            (entry, content)
        })
        .collect()
}

/// Checks exit 0, an empty standard error, and returns standard output.
fn accepted(app: &App, args: &[&str]) -> String {
    let output = bin(app, args);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{args:?}: {}",
        text(&output.stderr)
    );
    assert!(
        output.stderr.is_empty(),
        "{args:?}: {}",
        text(&output.stderr)
    );
    text(&output.stdout)
}

/// Checks exit 4, the status prefix, empty standard output,
/// and an unchanged test directory.
/// Returns the first line of standard error.
fn refused_output(
    app: &App,
    output: Output,
    before: &[(String, Option<Vec<u8>>)],
    status: &str,
    context: &str,
) -> String {
    let message = text(&output.stderr);
    assert_eq!(output.status.code(), Some(4), "{context}: {message}");
    assert!(
        output.stdout.is_empty(),
        "{context}: {}",
        text(&output.stdout)
    );
    assert!(
        message.starts_with(status),
        "{context}: expected {status}, got {message}"
    );
    assert_eq!(snapshot(app), before, "{context}: files changed");
    message.lines().next().unwrap().to_owned()
}

fn refused(app: &App, args: &[&str], status: &str) -> String {
    let before = snapshot(app);
    let output = bin(app, args);
    refused_output(app, output, &before, status, &format!("{args:?}"))
}

fn change<'a>(words: &[&'a str], request: &'a str, by: &'a str) -> Vec<&'a str> {
    let mut args = words.to_vec();
    args.extend(["--request", request, "--by", by]);
    args
}

fn shown(app: &App, task: &str) -> String {
    accepted(app, &["task", "show", "--id", task])
}

fn state_of(app: &App, task: &str) -> String {
    shown(app, task)
        .lines()
        .find_map(|line| line.strip_prefix("State: "))
        .unwrap()
        .to_owned()
}

fn revision(app: &App) -> String {
    accepted(app, &["revision"])
}

fn add_task(app: &App, task: &str, extra: &[&str]) {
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
        "--covers",
        "Req-1",
    ];
    args.extend(extra);
    app.change(&args);
}

/// Approved plan with Task-1 and an unrelated Task-2, Task-1 brought to `state`.
fn task_in(test: &str, state: &str) -> App {
    let app = App::new(test);
    approved_plan(&app);
    add_task(&app, "Task-2", &[]);
    let path: &[&str] = match state {
        "planned" => &[],
        "in-progress" => &["in-progress"],
        "verified" => &["in-progress", "verified"],
        "done" => &["in-progress", "verified", "done"],
        "waiting" => &["waiting"],
        "retired" => &["retired"],
        other => panic!("no path to {other}"),
    };
    for step in path {
        let mut args = vec!["task", "state", "--id", "Task-1", "--to", step];
        if *step == "waiting" {
            args.extend(["--reason", "Waits for the product owner"]);
        }
        app.change(&args);
    }
    assert_eq!(state_of(&app, "Task-1"), state);
    app
}

fn to_args(to: &str) -> Vec<&str> {
    let mut args = vec!["task", "state", "--id", "Task-1", "--to", to];
    if to == "waiting" {
        args.extend(["--reason", "Waits for the product owner"]);
    }
    args
}

// WFST-STORY-00002-Criterion-1 and WFST-FR-00013: every allowed change is accepted.

#[test]
fn wfst_story_00002_criterion_1_every_allowed_task_transition_is_accepted() {
    for (index, (from, to)) in ALLOWED.iter().enumerate() {
        let app = task_in(&format!("criterion_1_{index}"), from);
        let before = revision(&app);
        let args = change(&to_args(to), "Probe-1", "orchestrator");
        let output = accepted(&app, &args);
        assert!(!output.is_empty(), "{from} -> {to}: no next-step signal");
        assert_eq!(state_of(&app, "Task-1"), *to, "{from} -> {to}");
        assert_eq!(state_of(&app, "Task-2"), "planned", "{from} -> {to}");
        assert_ne!(revision(&app), before, "{from} -> {to}");
    }
}

// WFST-STORY-00002-Criterion-2 and WFST-FR-00013: every other change is refused.

#[test]
fn wfst_story_00002_criterion_2_every_disallowed_transition_names_task_current_and_requested_state()
{
    let mut refused_pairs = 0;
    for from in STATES {
        let app = task_in(&format!("criterion_2_{from}"), from);
        for to in STATES {
            if ALLOWED.contains(&(from, to)) {
                continue;
            }
            let args = change(&to_args(to), "Probe-1", "orchestrator");
            let line = refused(&app, &args, "409 Conflict: ");
            assert!(line.contains("Task-1"), "{from} -> {to}: {line}");
            assert!(line.contains(from), "{from} -> {to}: {line}");
            assert!(line.contains(to), "{from} -> {to}: {line}");
            assert!(!line.contains("Task-2"), "{from} -> {to}: {line}");
            refused_pairs += 1;
        }
        assert_eq!(state_of(&app, "Task-1"), from);
    }
    assert_eq!(refused_pairs, 36 - ALLOWED.len());
}

// WFST-FR-00012: an unknown state word is malformed input, not a transition.

#[test]
fn wfst_fr_00012_unknown_task_state_words_are_refused() {
    let app = task_in("fr_00012", "planned");
    for word in [
        "in progress",
        "In-Progress",
        "blocked",
        "complete",
        "",
        "done ",
    ] {
        let args = change(
            &["task", "state", "--id", "Task-1", "--to", word],
            "Probe-1",
            "planner",
        );
        refused(&app, &args, "400 Bad Request: ");
    }
}

// WFST-FR-00011: task kinds.

#[test]
fn wfst_fr_00011_task_kinds_through_the_command_line() {
    let app = App::new("fr_00011");
    approved_plan(&app);
    for (index, kind) in ["story", "rework", "defect", "cleanup"].iter().enumerate() {
        let task = format!("Task-{}", index + 10);
        app.change(&[
            "task",
            "add",
            "--id",
            &task,
            "--story",
            "Story-1",
            "--kind",
            kind,
            "--increment",
            "Inc-1",
        ]);
        assert!(shown(&app, &task).contains(&format!("Kind: {kind}")));
    }
    for kind in ["feature", "Story", "bug", ""] {
        let args = change(
            &[
                "task",
                "add",
                "--id",
                "Task-20",
                "--story",
                "Story-1",
                "--kind",
                kind,
                "--increment",
                "Inc-1",
            ],
            "Probe-1",
            "planner",
        );
        refused(&app, &args, "400 Bad Request: ");
    }
}

// WFST-FR-00009: every stored field shows on `task show`.

#[test]
fn wfst_fr_00009_task_show_holds_every_stored_field() {
    let app = task_in("fr_00009", "planned");
    add_task(&app, "Task-3", &["--depends", "Task-2"]);
    app.change(&[
        "task",
        "state",
        "--id",
        "Task-3",
        "--to",
        "waiting",
        "--reason",
        "Waits for Task-2",
    ]);
    app.change(&[
        "task",
        "update",
        "--id",
        "Task-3",
        "--changed-file",
        "src/a.rs",
        "--summary",
        "Adds a",
        "--finding",
        "Defect-1",
    ]);
    let task = shown(&app, "Task-3");
    for expected in [
        "Task: Task-3",
        "Story: Story-1",
        "Kind: story",
        "Increment: Inc-1",
        "Task-2",
        "Req-1",
        "Criterion-1",
        "State: waiting",
        "Waits for Task-2",
        "src/a.rs",
        "Adds a",
        "Defect-1",
    ] {
        assert!(task.contains(expected), "missing {expected}: {task}");
    }
}

// WFST-FR-00014 and WFST-FR-00015: start guards.

#[test]
fn wfst_fr_00014_start_waits_for_every_dependency() {
    let app = task_in("fr_00014", "planned");
    add_task(
        &app,
        "Task-3",
        &["--depends", "Task-1", "--depends", "Task-2"],
    );
    app.change(&["task", "state", "--id", "Task-1", "--to", "in-progress"]);
    app.change(&["task", "state", "--id", "Task-1", "--to", "verified"]);
    app.change(&["task", "state", "--id", "Task-1", "--to", "done"]);
    let start = change(
        &["task", "state", "--id", "Task-3", "--to", "in-progress"],
        "Probe-1",
        "orchestrator",
    );
    let line = refused(&app, &start, "409 Conflict: ");
    assert!(line.contains("Task-2"), "{line}");
    for step in ["in-progress", "verified", "done"] {
        app.change(&["task", "state", "--id", "Task-2", "--to", step]);
    }
    accepted(&app, &start);
    assert_eq!(state_of(&app, "Task-3"), "in-progress");
}

#[test]
fn wfst_fr_00015_start_needs_a_recorded_plan_approval() {
    let app = App::new("fr_00015");
    app.change(&["req", "status", "--id", "Req-1", "--status", "draft"]);
    app.change(&["story", "add", "--id", "Story-1", "--increment", "Inc-1"]);
    app.change(&[
        "task",
        "add",
        "--id",
        "Task-1",
        "--story",
        "Story-1",
        "--kind",
        "story",
        "--increment",
        "Inc-1",
    ]);
    let start = change(
        &["task", "state", "--id", "Task-1", "--to", "in-progress"],
        "Probe-1",
        "orchestrator",
    );
    refused(&app, &start, "409 Conflict: ");
    // Other changes do not need the approval.
    accepted(
        &app,
        &change(
            &["task", "state", "--id", "Task-1", "--to", "retired"],
            "Probe-2",
            "planner",
        ),
    );
}

// WFST-FR-00016 and WFST-FR-00023: wait reasons.

#[test]
fn wfst_fr_00016_waiting_needs_a_reason() {
    let app = task_in("fr_00016", "in-progress");
    let args = change(
        &["task", "state", "--id", "Task-1", "--to", "waiting"],
        "Probe-1",
        "planner",
    );
    refused(&app, &args, "409 Conflict: ");
}

#[test]
fn wfst_fr_00023_reason_with_any_other_target_is_refused() {
    let app = task_in("fr_00023", "in-progress");
    for to in ["verified", "planned", "retired"] {
        let args = change(
            &[
                "task",
                "state",
                "--id",
                "Task-1",
                "--to",
                to,
                "--reason",
                "Not a wait",
            ],
            "Probe-1",
            "planner",
        );
        refused(&app, &args, "409 Conflict: ");
    }
}

// WFST-FR-00017, WFST-FR-00022, and WFST-FR-00018: dependency rules.

#[test]
fn wfst_fr_00017_dependency_must_be_a_task_of_the_application() {
    let app = task_in("fr_00017", "planned");
    for dependency in ["Task-99", "Story-1", "Req-1"] {
        let args = change(
            &[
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
                "--depends",
                dependency,
            ],
            "Probe-1",
            "planner",
        );
        refused(&app, &args, "404 Not Found: ");
    }
}

#[test]
fn wfst_fr_00022_new_dependency_on_a_retired_task_is_refused() {
    let app = task_in("fr_00022", "retired");
    let add = change(
        &[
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
            "--depends",
            "Task-1",
        ],
        "Probe-1",
        "planner",
    );
    refused(&app, &add, "409 Conflict: ");
    let update = change(
        &["task", "update", "--id", "Task-2", "--depends", "Task-1"],
        "Probe-2",
        "planner",
    );
    refused(&app, &update, "409 Conflict: ");
}

#[test]
fn wfst_fr_00018_retired_task_leaves_every_dependency_list() {
    let app = task_in("fr_00018", "planned");
    add_task(
        &app,
        "Task-3",
        &["--depends", "Task-1", "--depends", "Task-2"],
    );
    add_task(&app, "Task-4", &["--depends", "Task-1"]);
    app.change(&["task", "state", "--id", "Task-1", "--to", "retired"]);
    let task_3 = shown(&app, "Task-3");
    assert!(!task_3.contains("Task-1"), "{task_3}");
    assert!(task_3.contains("Task-2"), "{task_3}");
    assert!(!shown(&app, "Task-4").contains("Task-1"));
}

// WFST-FR-00019 and WFST-FR-00024: no new task for a deferred or retired story.

#[test]
fn wfst_fr_00019_wfst_fr_00024_no_new_task_for_a_deferred_or_retired_story() {
    let app = task_in("fr_00019_00024", "planned");
    app.change(&["story", "add", "--id", "Story-2", "--increment", "Inc-1"]);
    app.change(&["story", "add", "--id", "Story-3", "--increment", "Inc-1"]);
    app.change(&["story", "defer", "--id", "Story-2"]);
    app.change(&["story", "retire", "--id", "Story-3"]);
    for story in ["Story-2", "Story-3"] {
        let args = change(
            &[
                "task",
                "add",
                "--id",
                "Task-5",
                "--story",
                story,
                "--kind",
                "story",
                "--increment",
                "Inc-1",
            ],
            "Probe-1",
            "planner",
        );
        refused(&app, &args, "409 Conflict: ");
    }
}

// WFST-FR-00070, WFST-FR-00071, WFST-FR-00072, and WFST-FR-00117:
// list and increment rules.

#[test]
fn wfst_fr_00070_00071_00072_duplicate_list_items_are_refused() {
    let app = task_in("fr_00070", "planned");
    for (flag, value) in [
        ("--depends", "Task-2"),
        ("--covers", "Req-1"),
        ("--done-when", "Criterion-2"),
    ] {
        let add = change(
            &[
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
                flag,
                value,
                flag,
                value,
            ],
            "Probe-1",
            "planner",
        );
        refused(&app, &add, "400 Bad Request: ");
        let update = change(
            &["task", "update", "--id", "Task-1", flag, value, flag, value],
            "Probe-2",
            "planner",
        );
        refused(&app, &update, "400 Bad Request: ");
    }
}

#[test]
fn wfst_fr_00117_new_task_needs_an_increment_that_a_story_names() {
    let app = task_in("fr_00117", "planned");
    let args = change(
        &[
            "task",
            "add",
            "--id",
            "Task-3",
            "--story",
            "Story-1",
            "--kind",
            "story",
            "--increment",
            "Inc-9",
        ],
        "Probe-1",
        "planner",
    );
    refused(&app, &args, "404 Not Found: ");
}

// WFST-FR-00135 to WFST-FR-00138, WFST-FR-00141, and WFST-FR-00142,
// on a task state change.

#[test]
fn wfst_fr_00135_00138_00142_task_state_work_lists_are_validated() {
    let app = task_in("fr_00135", "in-progress");
    let bad: [&[&str]; 4] = [
        &["--changed-file", "a.rs", "--summary", "A", "--summary", "B"],
        &[
            "--changed-file",
            "a.rs",
            "--changed-file",
            "b.rs",
            "--summary",
            "A",
        ],
        &[
            "--changed-file",
            "a.rs",
            "--summary",
            "A",
            "--changed-file",
            "a.rs",
            "--summary",
            "B",
        ],
        &["--finding", "Defect-1", "--clear-findings"],
    ];
    for extra in bad {
        let mut args = vec!["task", "state", "--id", "Task-1", "--to", "verified"];
        args.extend(extra);
        refused(
            &app,
            &change(&args, "Probe-1", "orchestrator"),
            "400 Bad Request: ",
        );
    }
}

#[test]
fn wfst_fr_00136_00137_00141_task_state_sets_files_and_findings() {
    let app = task_in("fr_00136", "in-progress");
    app.change(&[
        "task",
        "state",
        "--id",
        "Task-1",
        "--to",
        "verified",
        "--changed-file",
        "a.rs",
        "--summary",
        "Old summary",
        "--changed-file",
        "b.rs",
        "--summary",
        "Adds b",
    ]);
    app.change(&[
        "task",
        "state",
        "--id",
        "Task-1",
        "--to",
        "in-progress",
        "--changed-file",
        "a.rs",
        "--summary",
        "New summary",
        "--finding",
        "Defect-1",
        "--finding",
        "Defect-2",
    ]);
    let task = shown(&app, "Task-1");
    assert!(
        task.contains("New summary") && !task.contains("Old summary"),
        "{task}"
    );
    assert!(task.contains("b.rs") && task.contains("Adds b"), "{task}");
    assert_eq!(task.matches("a.rs").count(), 1, "{task}");
    assert!(
        task.contains("Defect-1") && task.contains("Defect-2"),
        "{task}"
    );
    app.change(&[
        "task",
        "state",
        "--id",
        "Task-1",
        "--to",
        "verified",
        "--finding",
        "Defect-3",
    ]);
    let task = shown(&app, "Task-1");
    assert!(
        task.contains("Defect-3") && !task.contains("Defect-1"),
        "{task}"
    );
    app.change(&[
        "task",
        "state",
        "--id",
        "Task-1",
        "--to",
        "done",
        "--clear-findings",
    ]);
    let task = shown(&app, "Task-1");
    assert!(!task.contains("Defect-"), "{task}");
}

// WFST-FR-00143 to WFST-FR-00152: task update.

#[test]
fn wfst_fr_00143_00144_00145_update_replaces_keeps_and_clears_lists() {
    let app = task_in("fr_00143", "planned");
    add_task(
        &app,
        "Task-3",
        &["--depends", "Task-1", "--done-when", "Criterion-2"],
    );
    app.change(&["task", "update", "--id", "Task-3", "--depends", "Task-2"]);
    let task = shown(&app, "Task-3");
    assert!(
        task.contains("Task-2") && !task.contains("Depends on: Task-1"),
        "{task}"
    );
    assert!(
        task.contains("Criterion-1") && task.contains("Criterion-2") && task.contains("Req-1"),
        "{task}"
    );
    app.change(&[
        "task",
        "update",
        "--id",
        "Task-3",
        "--clear-depends",
        "--clear-done-when",
        "--clear-covers",
    ]);
    let task = shown(&app, "Task-3");
    for gone in ["Task-2", "Criterion-", "Req-1"] {
        assert!(!task.contains(gone), "{gone}: {task}");
    }
}

#[test]
fn wfst_fr_00146_00147_00150_update_refusals() {
    let app = task_in("fr_00146", "planned");
    add_task(&app, "Task-3", &["--depends", "Task-1"]);
    let cases: [(&[&str], &str); 6] = [
        (
            &["--covers", "Req-1", "--clear-covers"],
            "400 Bad Request: ",
        ),
        (
            &["--done-when", "Criterion-1", "--clear-done-when"],
            "400 Bad Request: ",
        ),
        (&[], "400 Bad Request: "),
        (&["--depends", "Task-3"], "409 Conflict: "),
        (&["--changed-file", "a.rs"], "400 Bad Request: "),
        (
            &["--finding", "Defect-1", "--clear-findings"],
            "400 Bad Request: ",
        ),
    ];
    for (extra, status) in cases {
        let mut args = vec!["task", "update", "--id", "Task-3"];
        args.extend(extra);
        refused(&app, &change(&args, "Probe-1", "planner"), status);
    }
    // Task-1 depending on Task-3 closes the cycle Task-1, Task-3.
    let cycle = change(
        &["task", "update", "--id", "Task-1", "--depends", "Task-3"],
        "Probe-2",
        "planner",
    );
    refused(&app, &cycle, "409 Conflict: ");
}

#[test]
fn wfst_fr_00148_update_of_done_or_retired_task_is_refused() {
    for state in ["done", "retired"] {
        let app = task_in(&format!("fr_00148_{state}"), state);
        let args = change(
            &["task", "update", "--id", "Task-1", "--finding", "Defect-1"],
            "Probe-1",
            "planner",
        );
        refused(&app, &args, "409 Conflict: ");
    }
}

#[test]
fn wfst_fr_00149_update_lists_follow_the_new_task_rules() {
    let app = task_in("fr_00149", "planned");
    app.change(&["task", "state", "--id", "Task-2", "--to", "retired"]);
    refused(
        &app,
        &change(
            &["task", "update", "--id", "Task-1", "--depends", "Task-99"],
            "Probe-1",
            "planner",
        ),
        "404 Not Found: ",
    );
    refused(
        &app,
        &change(
            &["task", "update", "--id", "Task-1", "--depends", "Task-2"],
            "Probe-1",
            "planner",
        ),
        "409 Conflict: ",
    );
}

#[test]
fn wfst_fr_00151_00152_update_keeps_the_state_and_sets_work() {
    let app = task_in("fr_00151", "verified");
    app.change(&[
        "task",
        "update",
        "--id",
        "Task-1",
        "--changed-file",
        "a.rs",
        "--summary",
        "Adds a",
        "--finding",
        "Defect-1",
    ]);
    let task = shown(&app, "Task-1");
    assert!(task.contains("State: verified"), "{task}");
    assert!(
        task.contains("a.rs") && task.contains("Adds a") && task.contains("Defect-1"),
        "{task}"
    );
    app.change(&["task", "update", "--id", "Task-1", "--clear-findings"]);
    assert!(!shown(&app, "Task-1").contains("Defect-1"));
    assert_eq!(state_of(&app, "Task-1"), "verified");
}

// WFST-STORY-00002-Criterion-4: command shape refusals, WFST-AR-00054 to WFST-AR-00058.

#[test]
fn wfst_story_00002_criterion_4_command_shape_refusals_change_nothing() {
    let app = task_in("criterion_4", "in-progress");
    let cases: [&[&str]; 10] = [
        &[
            "task",
            "state",
            "--id",
            "Task-1",
            "--to",
            "verified",
            "--request",
            "Probe-1",
            "--by",
            "planner",
            "stray",
        ],
        &[
            "task",
            "state",
            "Task-1",
            "--to",
            "verified",
            "--request",
            "Probe-1",
            "--by",
            "planner",
        ],
        &[
            "task",
            "state",
            "--id",
            "Task-1",
            "--id",
            "Task-2",
            "--to",
            "verified",
            "--request",
            "Probe-1",
            "--by",
            "planner",
        ],
        &[
            "task",
            "state",
            "--id",
            "Task-1",
            "--to",
            "verified",
            "--request",
            "Probe-1",
            "--by",
            "planner",
            "--to",
        ],
        &[
            "task",
            "state",
            "--id",
            "Task-1",
            "--to",
            "verified",
            "--request",
            "Probe-1",
            "--by",
            "planner",
            "--reason",
        ],
        &[
            "task", "state", "--id", "Task-1", "--to", "verified", "--by", "planner",
        ],
        &[
            "task",
            "state",
            "--id",
            "Task-1",
            "--to",
            "verified",
            "--request",
            "Probe-1",
            "--by",
            "planner",
            "--to=done",
        ],
        &[
            "task",
            "state",
            "--id",
            "Task-1",
            "--to",
            "verified",
            "--request",
            "Probe-1",
            "--by",
            "planner",
            "-x",
        ],
        &[
            "task",
            "--id",
            "Task-1",
            "--to",
            "verified",
            "--request",
            "Probe-1",
            "--by",
            "planner",
        ],
        &[
            "Task",
            "state",
            "--id",
            "Task-1",
            "--to",
            "verified",
            "--request",
            "Probe-1",
            "--by",
            "planner",
        ],
    ];
    for args in cases {
        refused(&app, args, "400 Bad Request: ");
    }
    assert_eq!(state_of(&app, "Task-1"), "in-progress");
}

// WFST-AR-00073 and WFST-AR-00074: an empty or missing application directory.

#[test]
fn wfst_ar_00073_wfst_ar_00074_empty_or_missing_app_never_changes_the_current_directory() {
    let app = task_in("ar_00073", "in-progress");
    let before = snapshot(&app);
    let base = [
        "task",
        "state",
        "--id",
        "Task-1",
        "--to",
        "verified",
        "--request",
        "Probe-1",
        "--by",
        "planner",
    ];
    // The process runs inside the application directory,
    // so a fallback to `.` would change it.
    let mut empty = base.to_vec();
    empty.extend(["--app", ""]);
    let output = raw(&app.path(), &empty);
    refused_output(&app, output, &before, "400 Bad Request: ", "empty --app");
    let output = raw(&app.path(), &base);
    refused_output(&app, output, &before, "400 Bad Request: ", "no --app");
    let output = raw(&app.path(), &["task", "show", "--id", "Task-1"]);
    refused_output(
        &app,
        output,
        &before,
        "400 Bad Request: ",
        "read without --app",
    );
}

// WFST-FR-00002, WFST-FR-00006, and WFST-AR-00061: request ID shape.

#[test]
fn wfst_fr_00002_wfst_fr_00006_wfst_ar_00061_request_id_shape() {
    let app = task_in("fr_00006", "in-progress");
    let long = "R".repeat(65);
    for request in [
        "",
        " ",
        "Bad id",
        "-R1",
        ".R1",
        "R1;ls",
        "R/1",
        long.as_str(),
    ] {
        let args = change(
            &["task", "state", "--id", "Task-1", "--to", "verified"],
            request,
            "planner",
        );
        refused(&app, &args, "400 Bad Request: ");
    }
    refused(
        &app,
        &[
            "task", "state", "--id", "Task-1", "--to", "verified", "--by", "planner",
        ],
        "400 Bad Request: ",
    );
    refused(
        &app,
        &["task", "show", "--id", "Task-1", "--request", "R1"],
        "400 Bad Request: ",
    );
    refused(&app, &["revision", "--request", "R1"], "400 Bad Request: ");
    let longest = "R".repeat(64);
    accepted(
        &app,
        &change(
            &["task", "state", "--id", "Task-1", "--to", "verified"],
            &longest,
            "planner",
        ),
    );
}

// WFST-STORY-00002-Criterion-5: refusal kinds 422 also exit 4.

#[test]
fn wfst_story_00002_criterion_5_broken_state_file_refusal_exits_4() {
    let app = task_in("criterion_5", "in-progress");
    fs::write(app.state(), "not a state file\n").unwrap();
    let args = change(
        &["task", "state", "--id", "Task-1", "--to", "verified"],
        "Probe-1",
        "planner",
    );
    refused(&app, &args, "422 Unprocessable Content: ");
}

// WFST-STORY-00002-Criterion-6, WFST-FR-00003 to WFST-FR-00005, WFST-FR-00007,
// and WFST-AR-00049.

#[test]
fn wfst_fr_00003_wfst_fr_00007_repeat_replays_and_regenerates_the_report() {
    let app = task_in("fr_00003", "in-progress");
    let args = change(
        &["task", "state", "--id", "Task-1", "--to", "verified"],
        "Lost-1",
        "orchestrator",
    );
    let first = accepted(&app, &args);
    let state = app.state_text();
    assert!(
        state.contains("Lost-1"),
        "WFST-AR-00049: request ID not stored"
    );
    let report = fs::read(app.report()).unwrap();
    fs::remove_file(app.report()).unwrap();
    assert_eq!(accepted(&app, &args), first);
    assert_eq!(app.state_text(), state);
    assert_eq!(fs::read(app.report()).unwrap(), report);
}

#[test]
fn wfst_fr_00003_normalized_command_ignores_only_the_app_flag() {
    let app = task_in("fr_00003_app", "in-progress");
    let args = change(
        &["task", "state", "--id", "Task-1", "--to", "verified"],
        "Lost-1",
        "orchestrator",
    );
    let first = accepted(&app, &args);
    let state = app.state_text();
    // The same command with another spelling of the application directory is a repeat.
    let other_spelling = format!("{}/.", app.app_arg());
    let mut repeat = args.clone();
    repeat.extend(["--app", &other_spelling]);
    let output = raw(&app.root, &repeat);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    assert_eq!(text(&output.stdout), first);
    assert_eq!(app.state_text(), state);
}

#[test]
fn wfst_fr_00004_same_request_id_for_another_normalized_command_is_refused() {
    let app = task_in("fr_00004", "in-progress");
    accepted(
        &app,
        &change(
            &["task", "state", "--id", "Task-1", "--to", "verified"],
            "Lost-1",
            "orchestrator",
        ),
    );
    let others: [Vec<&str>; 3] = [
        change(
            &["task", "state", "--id", "Task-1", "--to", "done"],
            "Lost-1",
            "orchestrator",
        ),
        change(
            &["task", "state", "--id", "Task-1", "--to", "verified"],
            "Lost-1",
            "planner",
        ),
        change(
            &["task", "state", "--to", "verified", "--id", "Task-1"],
            "Lost-1",
            "orchestrator",
        ),
    ];
    for args in &others {
        let line = refused(&app, args, "409 Conflict: ");
        assert!(line.contains("Lost-1"), "{line}");
    }
}

#[test]
fn wfst_fr_00005_refused_command_stores_nothing_of_its_request_id() {
    let app = task_in("fr_00005", "in-progress");
    let before = revision(&app);
    refused(
        &app,
        &change(
            &["task", "state", "--id", "Task-1", "--to", "done"],
            "Reused-1",
            "orchestrator",
        ),
        "409 Conflict: ",
    );
    refused(
        &app,
        &change(
            &["task", "state", "--id", "Task-9", "--to", "verified"],
            "Reused-1",
            "orchestrator",
        ),
        "404 Not Found: ",
    );
    refused(
        &app,
        &change(
            &["task", "state", "--id", "Task-1", "--to", "verified"],
            "Reused-1",
            "developer",
        ),
        "403 Forbidden: ",
    );
    assert_eq!(revision(&app), before, "WFST-FR-00195");
    assert!(!app.state_text().contains("Reused-1"));
    accepted(
        &app,
        &change(
            &["task", "state", "--id", "Task-1", "--to", "verified"],
            "Reused-1",
            "orchestrator",
        ),
    );
}

// WFST-FR-00195 and WFST-FR-00196: the plan revision counts accepted changes only.

#[test]
fn wfst_fr_00195_wfst_fr_00196_revision_counts_applied_requests() {
    let app = task_in("fr_00195", "planned");
    let count = |app: &App| {
        app.state_text()
            .lines()
            .filter(|line| line.starts_with("request\t"))
            .count()
    };
    assert_eq!(revision(&app), format!("Revision: {}\n", count(&app)));
    let args = change(
        &["task", "state", "--id", "Task-1", "--to", "in-progress"],
        "Rev-1",
        "orchestrator",
    );
    accepted(&app, &args);
    let after = revision(&app);
    assert_eq!(after, format!("Revision: {}\n", count(&app)));
    accepted(&app, &args);
    assert_eq!(revision(&app), after);
}

// WFST-STORY-00002-Criterion-7 and Criterion-8: callers, WFST-FR-00197 and WFST-FR-00198.

#[test]
fn wfst_story_00002_criterion_7_8_caller_edges_on_task_state() {
    let app = task_in("criterion_7_8", "in-progress");
    let base = [
        "task",
        "state",
        "--id",
        "Task-1",
        "--to",
        "verified",
        "--request",
        "Probe-1",
    ];
    let with = |extra: &[&'static str]| {
        let mut args = base.to_vec();
        args.extend(extra);
        args
    };
    for extra in [
        &["--by"][..],
        &["--by", "\n"][..],
        &["--by", "  \t "][..],
        &["--by", "planner", "--by", "planner"][..],
    ] {
        refused(&app, &with(extra), "400 Bad Request: ");
    }
    for caller in [
        "PLANNER",
        " planner",
        "orchestrator-1",
        "root",
        "admin",
        "planner;id",
        "*",
        "product owner",
    ] {
        refused(&app, &with(&["--by", caller]), "403 Forbidden: ");
    }
    assert_eq!(state_of(&app, "Task-1"), "in-progress");
}

// WFST-AR-00118: the first broken rule decides the status.

#[test]
fn wfst_ar_00118_refusal_order_on_task_state() {
    let app = task_in("ar_00118", "in-progress");
    app.change(&["task", "state", "--id", "Task-2", "--to", "retired"]);
    accepted(
        &app,
        &change(
            &["task", "state", "--id", "Task-1", "--to", "verified"],
            "Used-1",
            "orchestrator",
        ),
    );
    // Argument shape before the caller.
    refused(
        &app,
        &[
            "task",
            "state",
            "--id",
            "Task-1",
            "--request",
            "Probe-1",
            "--by",
            "developer",
        ],
        "400 Bad Request: ",
    );
    refused(
        &app,
        &change(
            &["task", "state", "--id", "Task-1", "--to", "done"],
            "bad id",
            "developer",
        ),
        "400 Bad Request: ",
    );
    // Caller before the values and the named items.
    refused(
        &app,
        &change(
            &["task", "state", "--id", "Task-9", "--to", "bogus"],
            "Probe-1",
            "developer",
        ),
        "403 Forbidden: ",
    );
    // Request ID clash before the values.
    refused(
        &app,
        &change(
            &["task", "state", "--id", "Task-1", "--to", "bogus"],
            "Used-1",
            "orchestrator",
        ),
        "409 Conflict: ",
    );
    // Values before the named items and the state machine.
    refused(
        &app,
        &change(
            &["task", "state", "--id", "Task-9", "--to", "bogus"],
            "Probe-1",
            "orchestrator",
        ),
        "400 Bad Request: ",
    );
    // Named item before the state machine.
    refused(
        &app,
        &change(
            &["task", "state", "--id", "Task-9", "--to", "planned"],
            "Probe-1",
            "orchestrator",
        ),
        "404 Not Found: ",
    );
    // Caller before a broken state file.
    let saved = fs::read(app.state()).unwrap();
    fs::write(app.state(), "not a state file\n").unwrap();
    refused(
        &app,
        &change(
            &["task", "state", "--id", "Task-1", "--to", "done"],
            "Probe-1",
            "developer",
        ),
        "403 Forbidden: ",
    );
    // The state file before the values.
    refused(
        &app,
        &change(
            &["task", "state", "--id", "Task-1", "--to", "bogus"],
            "Probe-1",
            "orchestrator",
        ),
        "422 Unprocessable Content: ",
    );
    fs::write(app.state(), saved).unwrap();
    // Caller before a missing application path.
    let missing = app.root.join("missing").display().to_string();
    let mut args = change(
        &["task", "state", "--id", "Task-1", "--to", "done"],
        "Probe-1",
        "developer",
    );
    args.extend(["--app", &missing]);
    let before = snapshot(&app);
    let output = raw(&app.root, &args);
    refused_output(
        &app,
        output,
        &before,
        "403 Forbidden: ",
        "missing app, bad caller",
    );
}

// WFST-AR-00031, WFST-AR-00033, WFST-AR-00034: arguments are data and are validated.

#[test]
fn wfst_ar_00031_shell_and_markup_text_is_stored_verbatim_and_never_run() {
    let app = task_in("ar_00031", "in-progress");
    let reason = "$(touch pwned) `touch pwned2`; rm -rf pwned3 | cat > pwned4 <script>x</script> ' OR 1=1 --";
    accepted(
        &app,
        &change(
            &[
                "task", "state", "--id", "Task-1", "--to", "waiting", "--reason", reason,
            ],
            "Probe-1",
            "planner",
        ),
    );
    assert!(shown(&app, "Task-1").contains(reason));
    for name in ["pwned", "pwned2", "pwned3", "pwned4"] {
        assert!(
            !app.root.join(name).exists() && !app.path().join(name).exists(),
            "{name}"
        );
    }
}

#[test]
fn wfst_ar_00033_task_id_endpoints_and_alphabet() {
    let app = task_in("ar_00033", "planned");
    let longest = format!("T{}", "a".repeat(63));
    let too_long = format!("T{}", "a".repeat(64));
    // Valid identifiers pass validation and reach the item lookup.
    for valid in ["T", "9", longest.as_str(), "a.b_c-d"] {
        let args = change(
            &["task", "state", "--id", valid, "--to", "retired"],
            "Probe-1",
            "planner",
        );
        refused(&app, &args, "404 Not Found: ");
    }
    for invalid in [
        "",
        too_long.as_str(),
        ".T",
        "_T",
        "-T",
        "Task 1",
        "Task/1",
        "../Task-1",
        "Täsk-1",
    ] {
        let args = change(
            &["task", "state", "--id", invalid, "--to", "retired"],
            "Probe-1",
            "planner",
        );
        refused(&app, &args, "400 Bad Request: ");
    }
}

#[test]
fn wfst_ar_00034_wait_reason_endpoints_and_character_categories() {
    let app = task_in("ar_00034", "in-progress");
    let too_long = "a".repeat(2001);
    for invalid in [
        "",
        " ",
        "\n\n",
        too_long.as_str(),
        "a\u{7}b",
        "a\u{1b}b",
        "a\u{7f}b",
        "a\u{200b}b",
        "a\u{202e}b",
        "a\u{2028}b",
        "a\u{2029}b",
        "a\rb",
        // Line feeds are allowed only in answer text, WFST-AR-00037.
        "Line one\nLine two",
        "a\tb",
    ] {
        let args = change(
            &[
                "task", "state", "--id", "Task-1", "--to", "waiting", "--reason", invalid,
            ],
            "Probe-1",
            "planner",
        );
        refused(&app, &args, "400 Bad Request: ");
    }
    let longest = "a".repeat(2000);
    accepted(
        &app,
        &change(
            &[
                "task", "state", "--id", "Task-1", "--to", "waiting", "--reason", &longest,
            ],
            "Probe-2",
            "planner",
        ),
    );
    accepted(
        &app,
        &change(
            &["task", "state", "--id", "Task-1", "--to", "planned"],
            "Probe-3",
            "planner",
        ),
    );
    accepted(
        &app,
        &change(
            &[
                "task",
                "state",
                "--id",
                "Task-1",
                "--to",
                "waiting",
                "--reason",
                "Waits for é, ü, and 日本",
            ],
            "Probe-4",
            "planner",
        ),
    );
}

// WFST-AR-00071 and WFST-AR-00098: refused values are cut and escaped.

#[test]
fn wfst_ar_00071_wfst_ar_00098_refused_value_is_cut_and_escaped() {
    let app = task_in("ar_00071", "planned");
    let value = format!("é\\x\ty{}", "z".repeat(100));
    let line = refused(
        &app,
        &change(
            &["task", "state", "--id", "Task-1", "--to", &value],
            "Probe-1",
            "planner",
        ),
        "400 Bad Request: ",
    );
    let shown_value: String = value.chars().take(64).collect();
    let escaped = shown_value.replace('\\', "\\\\").replace('\t', "\\t");
    assert!(line.contains(&escaped), "{line}");
    assert!(
        !line.contains(&"z".repeat(61)),
        "more than 64 characters: {line}"
    );
    assert!(!line.contains('\t'), "{line}");
}

// WFST-AR-00094 and WFST-AR-00098: paths are shown in full and escaped.

#[test]
fn wfst_ar_00094_missing_application_directory_shows_the_full_path() {
    let app = App::bare("ar_00094_missing_application_directory");
    let missing = app
        .root
        .join("an application directory\\with\ta long name that is missing");
    let missing_text = missing.display().to_string();
    assert!(missing_text.chars().count() > 64);
    let expected = missing_text.replace('\\', "\\\\").replace('\t', "\\t");
    let args = [
        "task",
        "state",
        "--id",
        "Task-1",
        "--to",
        "done",
        "--request",
        "Probe-1",
        "--by",
        "planner",
        "--app",
        &missing_text,
    ];
    let before = snapshot(&app);
    let output = raw(&app.root, &args);
    let line = refused_output(&app, output, &before, "404 Not Found: ", "missing app");
    assert!(line.contains(&expected), "{line}");
}

// WFST-AR-00093 and WFST-AR-00116: every command is offered.

#[test]
fn wfst_ar_00093_wfst_ar_00116_every_named_command_is_known() {
    let app = task_in("ar_00093", "planned");
    for command in [
        "story add",
        "story defer",
        "story retire",
        "story bring-back",
        "story reopen",
        "task add",
        "task update",
        "task state",
        "acceptance record",
        "question add",
        "answer record",
        "req status",
        "finding record",
        "finding close",
        "finding reopen",
        "import",
        "next",
        "report",
        "revision",
        "task show",
        "story show",
        "answer find",
        "question list",
        "finding find",
        "finding list",
    ] {
        let words: Vec<&str> = command.split(' ').collect();
        let output = bin(&app, &words);
        let message = text(&output.stderr);
        assert!(
            !message.contains("unknown command") && !message.contains("unknown subcommand"),
            "{command}: {message}"
        );
    }
}

// WFST-AR-00159 and WFST-AR-00006: the order of the output of an accepted command.

const SIGNALS: [&str; 6] = [
    "Ask product owner",
    "Story acceptance",
    "Hand off to developer",
    "Hand off to tester",
    "Plan waiting",
    "Plan complete",
];

/// The result lines of WFST-AR-00161: `finding record`, `finding close`,
/// `finding reopen`, and `import`.
const RESULT_PREFIXES: [&str; 2] = ["Finding: ", "Imported: "];

const GATE_PREFIXES: [&str; 2] = ["Story done: ", "Increment done: "];

fn is_signal(line: &str) -> bool {
    SIGNALS.iter().any(|signal| line.starts_with(signal))
}

fn is_result(line: &str) -> bool {
    RESULT_PREFIXES
        .iter()
        .any(|prefix| line.starts_with(prefix))
}

fn is_gate(line: &str) -> bool {
    GATE_PREFIXES.iter().any(|prefix| line.starts_with(prefix))
}

/// Checks the order of WFST-AR-00159 on the output of an accepted change:
/// zero or one result line, then zero or more gate lines,
/// then exactly one next-step signal, whose own detail lines follow it.
/// Returns the result lines and the gate lines.
fn assert_change_output_order(output: &str) -> (Vec<&str>, Vec<&str>) {
    let lines: Vec<&str> = output.lines().collect();
    let first_signal = lines
        .iter()
        .position(|line| is_signal(line))
        .unwrap_or_else(|| panic!("no next-step signal: {output}"));
    let (lead, answer) = lines.split_at(first_signal);
    let results: Vec<&str> = lead
        .iter()
        .copied()
        .take_while(|line| is_result(line))
        .collect();
    assert!(results.len() <= 1, "more than one result line: {output}");
    let gates = &lead[results.len()..];
    assert!(
        gates.iter().all(|line| is_gate(line)),
        "a line before the signal is neither the result line nor a gate line: {output}"
    );
    assert_eq!(
        answer.iter().filter(|line| is_signal(line)).count(),
        1,
        "{output}"
    );
    assert!(
        !answer.iter().any(|line| is_result(line) || is_gate(line)),
        "a result or gate line after the signal: {output}"
    );
    (results, gates.to_vec())
}

#[test]
fn wfst_ar_00159_wfst_ar_00006_change_with_result_line_writes_it_before_the_signal() {
    let app = task_in("ar_00159_result", "verified");
    let output = accepted(
        &app,
        &change(
            &[
                "finding",
                "record",
                "--item",
                "Task-1",
                "--agent",
                "tester",
                "--location",
                "src/a.rs, fn main",
                "--text",
                "Synthetic finding outside the scope",
            ],
            "Probe-1",
            "orchestrator",
        ),
    );
    let (results, gates) = assert_change_output_order(&output);
    assert_eq!(results.len(), 1, "{output}");
    assert!(results[0].starts_with("Finding: Finding-1\t"), "{output}");
    assert!(gates.is_empty(), "{output}");
}

#[test]
fn wfst_ar_00159_wfst_ar_00006_change_without_result_line_writes_gates_then_one_signal() {
    let app = task_in("ar_00159_gates", "verified");
    app.change(&["task", "state", "--id", "Task-2", "--to", "retired"]);
    let output = accepted(
        &app,
        &change(
            &["task", "state", "--id", "Task-1", "--to", "done"],
            "Probe-1",
            "orchestrator",
        ),
    );
    let (results, gates) = assert_change_output_order(&output);
    assert!(results.is_empty() && gates.is_empty(), "{output}");
    let output = accepted(
        &app,
        &change(
            &[
                "acceptance",
                "record",
                "--story",
                "Story-1",
                "--result",
                "passed",
            ],
            "Probe-2",
            "orchestrator",
        ),
    );
    let (results, gates) = assert_change_output_order(&output);
    assert!(results.is_empty(), "{output}");
    assert_eq!(
        gates,
        ["Story done: Story-1", "Increment done: Inc-1"],
        "{output}"
    );
}

#[test]
fn wfst_ar_00159_wfst_ar_00006_read_command_writes_only_the_requested_data() {
    let app = task_in("ar_00159_read", "verified");
    let output = accepted(&app, &["task", "show", "--id", "Task-1"]);
    assert!(output.starts_with("Task: Task-1\n"), "{output}");
    assert!(
        !output
            .lines()
            .any(|line| is_result(line) || is_gate(line) || is_signal(line)),
        "{output}"
    );
    let output = accepted(&app, &["next"]);
    assert_eq!(output, "Hand off to tester: Task-1\n");
}
