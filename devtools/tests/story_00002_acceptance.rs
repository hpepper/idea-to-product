//! Confirm cases for WFST-STORY-00002:
//! task transitions through the `planstatemachine` binary.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`:
//! WFST-AR-00001, WFST-AR-00094,
//! and the command-level parts of WFST-AR-00006, WFST-AR-00008, WFST-AR-00055,
//! WFST-FR-00003, WFST-FR-00011, WFST-FR-00012, WFST-FR-00197, and WFST-FR-00198,
//! with WFST-STORY-00002-Criterion-4 to Criterion-8 in `devtools/docs/USER_STORIES.md`.
//! Criterion-1 and Criterion-2 are proven for every state pair by `tests/task_state.rs`
//! and `tests/task_refusal_and_isolation.rs`; the other rules of the story by the tests
//! named after their IDs.
//! These cases run each command in a new process, as an agent does.
//! Each test name starts with the requirement ID or criterion it verifies.
//! All data is synthetic.

mod cli_support;

use std::fs;
use std::process::{Command, Output};

use cli_support::{App, approved_plan, tree};

fn binary(app: &App, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_planstatemachine"))
        .args(args)
        .args(["--app", &app.app_arg()])
        .output()
        .unwrap()
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
}

/// Runs a command that must be accepted with exit status 0 and nothing on standard error.
fn accepted(app: &App, args: &[&str]) -> String {
    let output = binary(app, args);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{args:?}: {}",
        stderr(&output)
    );
    assert!(output.stderr.is_empty(), "{args:?}: {}", stderr(&output));
    stdout(&output)
}

/// Runs a command that must be refused with exit status 4 and `status` on standard error,
/// and checks that the `docs` tree, the state file, and the status report stay unchanged.
/// Returns the first line of standard error.
fn refused(app: &App, args: &[&str], status: &str) -> String {
    let files = tree(&app.docs());
    let state = fs::read(app.state()).ok();
    let report = fs::read(app.report()).ok();
    let output = binary(app, args);
    let message = stderr(&output);
    assert_eq!(output.status.code(), Some(4), "{args:?}: {message}");
    assert!(output.stdout.is_empty(), "{args:?}: output on refusal");
    assert!(message.starts_with(status), "{args:?}: {message}");
    assert_eq!(fs::read(app.state()).ok(), state, "{args:?}: state changed");
    assert_eq!(
        fs::read(app.report()).ok(),
        report,
        "{args:?}: report changed"
    );
    assert_eq!(tree(&app.docs()), files, "{args:?}: files changed");
    message.lines().next().unwrap().to_owned()
}

fn task_state(app: &App) -> String {
    let shown = accepted(app, &["task", "show", "--id", "Task-1"]);
    shown
        .lines()
        .find_map(|line| line.strip_prefix("State: "))
        .unwrap()
        .to_owned()
}

fn revision(app: &App) -> String {
    accepted(app, &["revision"])
}

/// The plan of `approved_plan` with Task-1 started, so Task-1 is in progress.
fn started(test: &str) -> App {
    let app = App::new(test);
    approved_plan(&app);
    app.change(&["task", "state", "--id", "Task-1", "--to", "in-progress"]);
    app
}

// WFST-AR-00001: one command per invocation.

#[test]
fn wfst_ar_00001_one_invocation_takes_exactly_one_command() {
    let app = started("ar_00001_one_command");
    let before = revision(&app);
    refused(&app, &["revision", "next"], "400 Bad Request: ");
    refused(&app, &["next", "revision"], "400 Bad Request: ");
    let second_command = [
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
        "task",
        "state",
        "--id",
        "Task-1",
        "--to",
        "done",
    ];
    let line = refused(&app, &second_command, "400 Bad Request: ");
    assert!(line.contains("'task'"), "{line}");
    // The first command alone is accepted, and applies only its own change.
    accepted(&app, &second_command[..10]);
    assert_eq!(task_state(&app), "verified");
    assert_ne!(revision(&app), before);
}

// WFST-AR-00094: refusal messages show paths in full.

#[test]
fn wfst_ar_00094_refusal_shows_the_full_docs_directory_path() {
    let app = App::bare("ar_00094_docs_path_of_a_very_long_application_directory_name");
    fs::create_dir_all(app.path()).unwrap();
    let docs = app.docs().display().to_string();
    assert!(
        docs.chars().count() > 64,
        "the path must be longer than a cut value"
    );
    let output = binary(&app, &["task", "show", "--id", "Task-1"]);
    let line = stderr(&output).lines().next().unwrap().to_owned();
    assert_eq!(output.status.code(), Some(4));
    assert!(line.starts_with("404 Not Found: "), "{line}");
    assert!(line.contains(&docs), "{line}");
    assert_eq!(app.tree(), vec!["app"]);
}

#[test]
fn wfst_ar_00094_refusal_shows_the_full_path_of_an_application_file() {
    let app = started("ar_00094_file_path_of_a_very_long_application_directory_name");
    let outside = app.root.join("outside.md");
    fs::write(&outside, "outside").unwrap();
    for file in [app.report(), app.state()] {
        let saved = fs::read(&file).unwrap();
        fs::remove_file(&file).unwrap();
        std::os::unix::fs::symlink(&outside, &file).unwrap();
        let path = file.display().to_string();
        assert!(path.chars().count() > 64);
        for args in [
            &["task", "show", "--id", "Task-1"][..],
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
            ][..],
        ] {
            let line = refused(&app, args, "403 Forbidden: ");
            assert!(line.contains(&path), "{line}");
        }
        fs::remove_file(&file).unwrap();
        fs::write(&file, saved).unwrap();
    }
    assert_eq!(fs::read_to_string(&outside).unwrap(), "outside");
}

// WFST-STORY-00002-Criterion-4: malformed commands change nothing.

#[test]
fn wfst_story_00002_criterion_4_malformed_task_commands_are_refused_unchanged() {
    let app = started("story_00002_criterion_4");
    let change = |words: &[&'static str]| {
        let mut args = words.to_vec();
        args.extend(["--request", "Probe-1", "--by", "planner"]);
        args
    };
    let cases: Vec<Vec<&str>> = vec![
        // Unknown command name and unknown subcommand.
        change(&["task", "move", "--id", "Task-1", "--to", "verified"]),
        change(&["tasks", "state", "--id", "Task-1", "--to", "verified"]),
        // Unknown flag.
        change(&[
            "task", "state", "--id", "Task-1", "--to", "verified", "--force",
        ]),
        // Missing required flag.
        change(&["task", "state", "--id", "Task-1"]),
        change(&["task", "state", "--to", "verified"]),
        // Malformed values: state, task ID, kind, wait reason, and changed file.
        change(&["task", "state", "--id", "Task-1", "--to", "Verified"]),
        change(&["task", "state", "--id", "Task-1", "--to", "in_progress"]),
        change(&["task", "state", "--id", "Task 1", "--to", "verified"]),
        change(&["task", "state", "--id", "-Task-1", "--to", "verified"]),
        change(&[
            "task", "state", "--id", "Task-1", "--to", "waiting", "--reason", " ",
        ]),
        change(&[
            "task", "state", "--id", "Task-1", "--to", "waiting", "--reason", "a\u{7}b",
        ]),
        change(&[
            "task",
            "state",
            "--id",
            "Task-1",
            "--to",
            "verified",
            "--changed-file",
            "src/a.rs",
        ]),
        change(&[
            "task",
            "add",
            "--id",
            "Task-2",
            "--story",
            "Story-1",
            "--kind",
            "feature",
            "--increment",
            "Inc-1",
            "--done-when",
            "Criterion-1",
        ]),
        change(&["task", "update", "--id", "Task-1", "--depends", "Task-1;rm"]),
    ];
    for args in &cases {
        refused(&app, args, "400 Bad Request: ");
    }
    assert_eq!(task_state(&app), "in-progress");
}

// WFST-STORY-00002-Criterion-5: the exit status tells a refusal from an accepted command.

#[test]
fn wfst_story_00002_criterion_5_every_refusal_kind_exits_4_and_an_accepted_change_exits_0() {
    let app = started("story_00002_criterion_5");
    let base = |to: &'static str, by: &'static str| {
        vec![
            "task",
            "state",
            "--id",
            "Task-1",
            "--to",
            to,
            "--request",
            "Probe-1",
            "--by",
            by,
        ]
    };
    // 400: invalid arguments; 403: caller; 404: unknown task; 409: state machine rule.
    refused(&app, &base("bogus", "planner"), "400 Bad Request: ");
    refused(&app, &base("verified", "developer"), "403 Forbidden: ");
    let mut unknown = base("verified", "planner");
    unknown[3] = "Task-9";
    refused(&app, &unknown, "404 Not Found: ");
    refused(&app, &base("done", "planner"), "409 Conflict: ");
    let output = binary(&app, &base("verified", "orchestrator"));
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(output.stderr.is_empty());
    assert_eq!(task_state(&app), "verified");
}

// WFST-STORY-00002-Criterion-6: a repeated change after a lost response applies once.

#[test]
fn wfst_story_00002_criterion_6_repeated_task_state_in_a_new_process_applies_once() {
    let app = started("story_00002_criterion_6_state");
    let command = [
        "task",
        "state",
        "--id",
        "Task-1",
        "--to",
        "verified",
        "--changed-file",
        "src/a.rs",
        "--summary",
        "Adds a",
        "--request",
        "Lost-1",
        "--by",
        "orchestrator",
    ];
    let first = accepted(&app, &command);
    let state = app.state_text();
    let after_first = revision(&app);
    // The response is lost; the agent sends the same command again.
    assert_eq!(accepted(&app, &command), first);
    assert_eq!(app.state_text(), state);
    assert_eq!(revision(&app), after_first);
    // A later change does not make the repeat apply again.
    app.change(&["task", "state", "--id", "Task-1", "--to", "done"]);
    let state = app.state_text();
    assert_eq!(accepted(&app, &command), first);
    assert_eq!(app.state_text(), state);
    assert_eq!(task_state(&app), "done");
    let shown = accepted(&app, &["task", "show", "--id", "Task-1"]);
    assert_eq!(
        shown.matches("Changed file: src/a.rs").count(),
        1,
        "{shown}"
    );
}

#[test]
fn wfst_story_00002_criterion_6_repeated_task_update_in_a_new_process_applies_once() {
    let app = started("story_00002_criterion_6_update");
    let command = [
        "task",
        "update",
        "--id",
        "Task-1",
        "--finding",
        "Defect-1",
        "--request",
        "Lost-2",
        "--by",
        "planner",
    ];
    let first = accepted(&app, &command);
    let state = app.state_text();
    assert_eq!(accepted(&app, &command), first);
    assert_eq!(app.state_text(), state);
    let shown = accepted(&app, &["task", "show", "--id", "Task-1"]);
    assert_eq!(shown.matches("Defect-1").count(), 1, "{shown}");
}

// WFST-STORY-00002-Criterion-7 and Criterion-8: only allowed callers change task states.

#[test]
fn wfst_story_00002_criterion_7_task_change_without_caller_is_refused_unchanged() {
    let app = started("story_00002_criterion_7");
    let change = [
        "task",
        "state",
        "--id",
        "Task-1",
        "--to",
        "verified",
        "--request",
        "Probe-1",
    ];
    refused(&app, &change, "400 Bad Request: ");
    for blank in ["", " ", "\t"] {
        let mut args = change.to_vec();
        args.extend(["--by", blank]);
        refused(&app, &args, "400 Bad Request: ");
    }
    let update = [
        "task",
        "update",
        "--id",
        "Task-1",
        "--finding",
        "Defect-1",
        "--request",
        "Probe-1",
    ];
    refused(&app, &update, "400 Bad Request: ");
    assert_eq!(task_state(&app), "in-progress");
}

#[test]
fn wfst_story_00002_criterion_8_task_change_by_another_caller_is_refused_unchanged() {
    let app = started("story_00002_criterion_8");
    for caller in [
        "developer",
        "tester",
        "reviewer",
        "business-analyst",
        "Orchestrator",
        "planner ",
        "product-owner",
    ] {
        for command in [
            &["task", "state", "--id", "Task-1", "--to", "verified"][..],
            &["task", "update", "--id", "Task-1", "--finding", "Defect-1"][..],
        ] {
            let mut args = command.to_vec();
            args.extend(["--request", "Probe-1", "--by", caller]);
            refused(&app, &args, "403 Forbidden: ");
        }
    }
    assert_eq!(task_state(&app), "in-progress");
    // Each allowed caller is accepted on the same change kinds.
    for (caller, to) in [
        ("orchestrator", "verified"),
        ("planner", "in-progress"),
        ("architect", "verified"),
    ] {
        let request = format!("Allowed-{caller}");
        accepted(
            &app,
            &[
                "task",
                "state",
                "--id",
                "Task-1",
                "--to",
                to,
                "--request",
                &request,
                "--by",
                caller,
            ],
        );
        assert_eq!(task_state(&app), to, "{caller}");
    }
}
