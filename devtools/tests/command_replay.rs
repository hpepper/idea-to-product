//! The request log of the command line, through `devtools::cli::run`.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`:
//! WFST-AR-00049, WFST-AR-00067, and WFST-FR-00003 to WFST-FR-00007.
//! Design: DD-003 in `devtools/docs/DESIGN.md`.
//! Each test name starts with the requirement ID it verifies.
//! Tests marked `ignore` prove an open defect; run them with `cargo test -- --ignored`.
//! All data is synthetic.

mod cli_support;

use std::fs;

use cli_support::{App, approved_plan};
use devtools::id::RequestId;
use devtools::report;

const STORY_ADD: [&str; 7] = [
    "story",
    "add",
    "--id",
    "Story-2",
    "--increment",
    "Inc-1",
    "--request",
];

fn story_add(request: &str) -> Vec<&str> {
    let mut args = STORY_ADD.to_vec();
    args.push(request);
    args.extend(["--by", "planner"]);
    args
}

fn request(value: &str) -> RequestId {
    value.parse().unwrap()
}

// WFST-FR-00003: the same command replays the first output.

#[test]
fn wfst_fr_00003_same_command_replays_first_output_and_changes_nothing() {
    let app = App::new("replay_same");
    approved_plan(&app);
    let first = app.ok(&story_add("Request-1"));
    let state = app.state_text();
    let report_text = fs::read_to_string(app.report()).unwrap();

    let second = app.ok(&story_add("Request-1"));
    assert_eq!(second, first);
    assert_eq!(app.state_text(), state);
    assert_eq!(fs::read_to_string(app.report()).unwrap(), report_text);
    assert_eq!(app.plan().stories().len(), 2);
}

#[test]
fn wfst_fr_00003_replay_writes_first_output_after_later_changes() {
    let app = App::new("replay_later");
    approved_plan(&app);
    let first = app.ok(&story_add("Request-1"));
    assert_eq!(first, "Story acceptance: Story-2\n");
    app.change(&["story", "retire", "--id", "Story-2"]);
    let state = app.state_text();
    // The plan now answers differently, but the replay writes the first output.
    assert_ne!(app.ok(&["next"]), first);
    assert_eq!(app.ok(&story_add("Request-1")), first);
    assert_eq!(app.state_text(), state);
}

#[test]
fn wfst_fr_00003_application_path_is_not_part_of_the_command() {
    let app = App::new("replay_app_path");
    approved_plan(&app);
    let first = app.ok(&story_add("Request-1"));
    // The same application through another spelling of its path.
    let other = format!("{}/./", app.app_arg());
    let mut args: Vec<std::ffi::OsString> =
        story_add("Request-1").into_iter().map(Into::into).collect();
    args.extend(["--app".into(), other.into()]);
    let outcome = devtools::cli::run(&args, cli_support::TODAY);
    assert_eq!(outcome.exit, 0, "{}", outcome.stderr);
    assert_eq!(outcome.stdout, first);
    assert_eq!(app.plan().stories().len(), 2);
}

#[test]
fn wfst_fr_00003_replay_with_gate_lines_replays_them() {
    let app = App::new("replay_gates");
    approved_plan(&app);
    for to in ["in-progress", "verified", "done"] {
        app.change(&["task", "state", "--id", "Task-1", "--to", to]);
    }
    let args = [
        "acceptance",
        "record",
        "--story",
        "Story-1",
        "--result",
        "passed",
        "--request",
        "Request-1",
        "--by",
        "planner",
    ];
    let first = app.ok(&args);
    assert_eq!(
        first,
        "Story done: Story-1\nIncrement done: Inc-1\nPlan complete\n"
    );
    assert_eq!(app.ok(&args), first);
}

// WFST-FR-00004: a different command with the same request ID is refused.

#[test]
fn wfst_fr_00004_different_command_with_same_request_id_is_a_conflict() {
    let app = App::new("clash_different");
    approved_plan(&app);
    app.ok(&story_add("Request-1"));
    for args in [
        &[
            "story",
            "add",
            "--id",
            "Story-3",
            "--increment",
            "Inc-1",
            "--request",
            "Request-1",
            "--by",
            "planner",
        ][..],
        &[
            "story",
            "add",
            "--id",
            "Story-2",
            "--increment",
            "Inc-2",
            "--request",
            "Request-1",
            "--by",
            "planner",
        ][..],
        &[
            "story",
            "retire",
            "--id",
            "Story-2",
            "--request",
            "Request-1",
            "--by",
            "planner",
        ][..],
        // The setup request IDs are taken too.
        &["story", "retire", "--id", "Story-2", "--request", "Setup-1"][..],
    ] {
        let outcome = app.refused(args, 409);
        assert!(outcome.stderr.contains("request ID"), "{}", outcome.stderr);
    }
}

#[test]
fn wfst_fr_00004_flags_in_another_order_are_a_conflict() {
    let app = App::new("clash_order");
    approved_plan(&app);
    app.ok(&story_add("Request-1"));
    app.refused(
        &[
            "story",
            "add",
            "--increment",
            "Inc-1",
            "--id",
            "Story-2",
            "--request",
            "Request-1",
            "--by",
            "planner",
        ],
        409,
    );
    // List items in another order are another command too.
    app.ok(&[
        "story",
        "add",
        "--id",
        "Story-3",
        "--increment",
        "Inc-1",
        "--depends",
        "Story-1",
        "--depends",
        "Story-2",
        "--request",
        "Request-2",
        "--by",
        "planner",
    ]);
    app.refused(
        &[
            "story",
            "add",
            "--id",
            "Story-3",
            "--increment",
            "Inc-1",
            "--depends",
            "Story-2",
            "--depends",
            "Story-1",
            "--request",
            "Request-2",
            "--by",
            "planner",
        ],
        409,
    );
}

/// Regression test for Defect-4:
/// a value that looks like a flag, such as an answer `--request`, stays in the command,
/// so two different commands never share one normalized command.
#[test]
fn wfst_fr_00004_flag_like_value_cannot_alias_another_command() {
    let app = App::new("clash_alias");
    approved_plan(&app);
    let base = [
        "answer",
        "record",
        "--item",
        "Task-1",
        "--agent",
        "orchestrator",
        "--question",
        "Ready?",
    ];
    // The answer text is `--request`; the request ID is Request-1.
    let mut first = base.to_vec();
    first.extend(["--answer", "--request", "--request", "Request-1"]);
    app.ok(&first);
    // The answer text is `Request-1`; same request ID.
    let mut second = base.to_vec();
    second.extend(["--answer", "Request-1", "--request", "Request-1"]);
    app.refused(&second, 409);
}

/// Regression test for Defect-4, second form:
/// an argument equal to `--app` as a value.
#[test]
fn wfst_fr_00004_value_equal_to_app_flag_cannot_alias_another_command() {
    let app = App::new("clash_alias_app");
    approved_plan(&app);
    let app_arg = app.app_arg();
    let base = [
        "answer",
        "record",
        "--item",
        "Task-1",
        "--agent",
        "orchestrator",
        "--question",
        "Ready?",
    ];
    // The answer text is `--app`, then the real `--app` flag follows directly.
    let mut first: Vec<&str> = base.to_vec();
    first.extend([
        "--answer",
        "--app",
        "--request",
        "Request-1",
        "--by",
        "planner",
        "--app",
        &app_arg,
    ]);
    let outcome = devtools::cli::run(
        &first
            .iter()
            .map(Into::into)
            .collect::<Vec<std::ffi::OsString>>(),
        cli_support::TODAY,
    );
    assert_eq!(outcome.exit, 0, "{}", outcome.stderr);
    let plan = app.plan();
    let logged = &plan.request(&request("Request-1")).unwrap().command;
    assert!(
        logged.iter().any(|arg| arg == "--app"),
        "the answer text --app is missing from the logged command: {logged:?}"
    );
}

/// Regression test for Defect-7:
/// the normalized command drops only `--app` and its value,
/// so the position of `--request` is part of it.
#[test]
fn wfst_ar_00049_normalized_command_keeps_the_request_flag() {
    let app = App::new("normalized_request");
    approved_plan(&app);
    app.ok(&[
        "story",
        "add",
        "--request",
        "Request-1",
        "--by",
        "planner",
        "--id",
        "Story-2",
        "--increment",
        "Inc-1",
    ]);
    let plan = app.plan();
    let logged = &plan.request(&request("Request-1")).unwrap().command;
    assert_eq!(
        logged,
        &[
            "story",
            "add",
            "--request",
            "Request-1",
            "--by",
            "planner",
            "--id",
            "Story-2",
            "--increment",
            "Inc-1"
        ]
    );
    // The same flags with `--request` moved are a different normalized command.
    app.refused(
        &[
            "story",
            "add",
            "--id",
            "Story-2",
            "--increment",
            "Inc-1",
            "--request",
            "Request-1",
            "--by",
            "planner",
        ],
        409,
    );
}

// WFST-FR-00005: a refused command stores nothing of its request ID.

#[test]
fn wfst_fr_00005_refused_command_stores_no_request_id() {
    let app = App::new("refused_request");
    approved_plan(&app);
    app.refused(
        &[
            "story",
            "add",
            "--id",
            "Story-1",
            "--increment",
            "Inc-1",
            "--request",
            "Request-1",
            "--by",
            "planner",
        ],
        409,
    );
    app.refused(
        &[
            "story",
            "add",
            "--id",
            "-bad",
            "--increment",
            "Inc-1",
            "--request",
            "Request-1",
            "--by",
            "planner",
        ],
        400,
    );
    assert!(app.plan().request(&request("Request-1")).is_none());
    assert!(!app.state_text().contains("Request-1"));
    // The ID is still free for another command.
    app.ok(&story_add("Request-1"));
    assert!(app.plan().request(&request("Request-1")).is_some());
}

// WFST-FR-00006: request IDs follow the identifier rule.

#[test]
fn wfst_fr_00006_invalid_request_id_is_refused() {
    let app = App::new("request_id_rule");
    approved_plan(&app);
    let too_long = format!("Request-{}", "1".repeat(57));
    assert_eq!(too_long.len(), 65);
    for bad in [
        "-Request-1",
        "Request 1",
        "Request/1",
        "",
        too_long.as_str(),
        "Request-1\n",
    ] {
        app.refused(&story_add(bad), 400);
    }
    let longest = format!("Request-{}", "1".repeat(56));
    assert_eq!(longest.len(), 64);
    app.ok(&story_add(&longest));
}

// WFST-FR-00007: a replay rewrites the status report.

#[test]
fn wfst_fr_00007_replay_rewrites_a_deleted_report() {
    let app = App::new("replay_deleted_report");
    approved_plan(&app);
    let first = app.ok(&story_add("Request-1"));
    let state = app.state_text();
    fs::remove_file(app.report()).unwrap();
    assert_eq!(app.ok(&story_add("Request-1")), first);
    app.assert_report_current();
    assert_eq!(app.state_text(), state);
}

#[test]
fn wfst_fr_00007_replay_rewrites_a_stale_report() {
    let app = App::new("replay_stale_report");
    approved_plan(&app);
    app.ok(&story_add("Request-1"));
    fs::write(app.report(), "# Stale report\n").unwrap();
    app.ok(&story_add("Request-1"));
    assert_eq!(
        fs::read_to_string(app.report()).unwrap(),
        report::write(&app.plan())
    );
}

// WFST-AR-00049: the request log in the state file.

#[test]
fn wfst_ar_00049_state_file_holds_request_command_and_first_output() {
    let app = App::new("request_log");
    approved_plan(&app);
    let output = app.ok(&story_add("Request-1"));
    let plan = app.plan();
    let record = plan.request(&request("Request-1")).unwrap();
    assert_eq!(record.output, output);
    let command: Vec<&str> = record.command.iter().map(String::as_str).collect();
    assert_eq!(command[..6], STORY_ADD[..6]);
    assert!(!command.contains(&"--app"));
    assert!(!command.iter().any(|arg| arg.contains(&app.app_arg())));
    // One record per applied request: four setup requests and this one.
    let records = app
        .state_text()
        .lines()
        .filter(|line| line.starts_with("request\t"))
        .count();
    assert_eq!(records, 5);
}

#[test]
fn wfst_ar_00049_hostile_text_in_logged_command_round_trips() {
    let app = App::new("request_log_hostile");
    approved_plan(&app);
    let answer = "Line one\nline \\n two, with comma\tand key=value";
    let answer = answer.replace('\t', " ");
    let args = [
        "answer",
        "record",
        "--item",
        "Task-1",
        "--agent",
        "orchestrator",
        "--question",
        "Ready?",
        "--answer",
        answer.as_str(),
        "--request",
        "Request-1",
        "--by",
        "planner",
    ];
    let first = app.ok(&args);
    let plan = app.plan();
    let record = plan.request(&request("Request-1")).unwrap();
    assert!(record.command.contains(&answer));
    // The state file still loads, and the replay matches the hostile command exactly.
    assert_eq!(app.ok(&args), first);
    assert_eq!(app.plan().answers().len(), 2);
}

// WFST-AR-00067: a request ID twice in the state file.

#[test]
fn wfst_ar_00067_request_id_twice_in_state_file_refuses_every_command() {
    let app = App::new("request_twice");
    approved_plan(&app);
    let text = app.state_text();
    let last = text.lines().last().unwrap();
    assert!(last.starts_with("request\t"));
    fs::write(app.state(), format!("{text}{last}\n")).unwrap();
    for args in [
        &["next"][..],
        &["report"][..],
        &[
            "story",
            "add",
            "--id",
            "Story-2",
            "--increment",
            "Inc-1",
            "--request",
            "Request-1",
            "--by",
            "planner",
        ][..],
    ] {
        let outcome = app.refused(args, 422);
        assert!(outcome.stderr.contains("line "), "{}", outcome.stderr);
    }
}
