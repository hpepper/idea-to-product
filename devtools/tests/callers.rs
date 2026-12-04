//! The plan revision and the caller of a state-changing command.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`:
//! WFST-AR-00056, WFST-AR-00073, WFST-AR-00116 to WFST-AR-00118,
//! and WFST-FR-00195 to WFST-FR-00198.
//! Design: DD-003 and DD-011 in `devtools/docs/DESIGN.md`.
//! Each test name starts with the requirement ID it verifies.
//! The tests pass `--by` themselves,
//! so the default `--by planner` of `App::run` never applies.
//! All data is synthetic.

mod cli_support;

use std::ffi::OsString;
use std::fs;

use cli_support::{App, TODAY, assert_refusal};
use devtools::cli::run;

const CALLERS: [&str; 3] = ["orchestrator", "planner", "architect"];

/// Callers that may not change the state, WFST-FR-00198.
const REFUSED_CALLERS: [&str; 10] = [
    "developer",
    "tester",
    "reviewer",
    "Planner",
    "PLANNER",
    "Orchestrator",
    "Architect",
    " planner",
    "planner ",
    "orchestrator|planner|architect",
];

/// Caller values that are empty or hold only whitespace, WFST-FR-00197.
const BLANK_CALLERS: [&str; 6] = ["", " ", "\t", " \t \n", "\u{a0}", "\u{3000}"];

const STORY_ADD: [&str; 6] = ["story", "add", "--id", "Story-9", "--increment", "Inc-1"];

/// Appends a request ID and a caller to a change.
fn with(args: &[&str], request: &str, by: &str) -> Vec<String> {
    let mut all: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
    all.extend(["--request".to_owned(), request.to_owned()]);
    all.extend(["--by".to_owned(), by.to_owned()]);
    all
}

fn strs(args: &[String]) -> Vec<&str> {
    args.iter().map(String::as_str).collect()
}

/// The revision that the `revision` command prints, WFST-FR-00196.
fn revision(app: &App) -> usize {
    let output = app.ok(&["revision"]);
    let number = output
        .strip_prefix("Revision: ")
        .and_then(|rest| rest.strip_suffix('\n'))
        .unwrap_or_else(|| panic!("unexpected revision output {output:?}"));
    assert!(
        number.chars().all(|c| c.is_ascii_digit()) && !number.is_empty(),
        "{output:?}"
    );
    number.parse().unwrap()
}

/// Runs a change by a caller, checks that the revision rises by exactly one,
/// and that the revision equals the number of request records, WFST-FR-00195.
fn accepted(app: &App, args: &[&str], request: &str, by: &str) -> String {
    let before = revision(app);
    let output = app.ok(&strs(&with(args, request, by)));
    let after = revision(app);
    assert_eq!(after, before + 1, "{args:?} by {by}");
    assert_eq!(after, request_records(app), "{args:?}");
    output
}

/// Runs a refused change and checks the status, both files, and the revision.
fn refused(app: &App, args: &[String], status: u16) -> String {
    let before = revision(app);
    let outcome = app.refused(&strs(args), status);
    assert_eq!(revision(app), before, "{args:?}");
    outcome.stderr
}

/// Runs every change kind but `import` with one caller, each accepted.
fn every_change_kind(app: &App, by: &str) {
    let mut number = 0;
    let mut change = |args: &[&str]| {
        number += 1;
        accepted(app, args, &format!("{by}-r{number}"), by)
    };
    change(&["req", "status", "--id", "Req-1", "--status", "draft"]);
    change(&["req", "status", "--id", "Req-1", "--status", "approved"]);
    change(&["story", "add", "--id", "Story-1", "--increment", "Inc-1"]);
    change(&[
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
        "--done-when",
        "Criterion-1",
        "--covers",
        "Req-1",
    ]);
    change(&[
        "answer",
        "record",
        "--item",
        "plan",
        "--agent",
        "orchestrator",
        "--question",
        "Approve the plan?",
        "--answer",
        "Yes.",
        "--approves-plan",
    ]);
    change(&[
        "task",
        "update",
        "--id",
        "Task-1",
        "--done-when",
        "Criterion-1",
        "--done-when",
        "Criterion-2",
    ]);
    change(&[
        "question",
        "add",
        "--id",
        "Q-1",
        "--item",
        "Task-1",
        "--text",
        "Split it?",
        "--option",
        "yes",
        "--option",
        "no",
        "--default",
        "no",
    ]);
    change(&[
        "answer",
        "record",
        "--item",
        "Task-1",
        "--agent",
        "planner",
        "--question",
        "Split it?",
        "--answer",
        "No.",
        "--question-id",
        "Q-1",
    ]);
    for to in ["in-progress", "verified", "done"] {
        change(&["task", "state", "--id", "Task-1", "--to", to]);
    }
    change(&[
        "acceptance",
        "record",
        "--story",
        "Story-1",
        "--result",
        "passed",
    ]);
    change(&["story", "reopen", "--id", "Story-1", "--recheck", "Req-1"]);
    change(&["story", "add", "--id", "Story-2", "--increment", "Inc-1"]);
    change(&["story", "defer", "--id", "Story-2"]);
    change(&[
        "story",
        "bring-back",
        "--id",
        "Story-2",
        "--increment",
        "Inc-1",
    ]);
    change(&["story", "retire", "--id", "Story-2"]);
    change(&[
        "finding",
        "record",
        "--agent",
        "tester",
        "--item",
        "Task-1",
        "--location",
        "src/a.rs",
        "--text",
        "Synthetic finding",
    ]);
    change(&["finding", "close", "--id", "Finding-1", "--reason", "Fixed"]);
    change(&["finding", "reopen", "--id", "Finding-1", "--reason", "Back"]);
}

/// A plan with one request record, Story-1 in Inc-1, by the planner.
fn one_story(app: &App) {
    accepted(
        app,
        &["story", "add", "--id", "Story-1", "--increment", "Inc-1"],
        "Setup-1",
        "planner",
    );
}

/// A minimal import file outside the application directory.
fn import_file(app: &App) -> String {
    let path = app.root.join("import.txt");
    fs::write(
        &path,
        "planstatemachine-state 1\nincrement\tid=Inc-1\nstory\tid=Story-1\tincrement=Inc-1\tplacement=active\tacceptance=pending\tfailed=0\n",
    )
    .unwrap();
    path.display().to_string()
}

// WFST-FR-00195, WFST-FR-00196: the revision.

#[test]
fn wfst_fr_00196_revision_is_0_without_a_state_file() {
    let app = App::new("callers_revision_missing");
    assert_eq!(app.ok(&["revision"]), "Revision: 0\n");
    // A read-only command creates no file.
    assert_eq!(app.tree(), vec!["app", "app/docs"]);
}

#[test]
fn wfst_fr_00196_revision_output_is_one_line() {
    let app = App::new("callers_revision_line");
    one_story(&app);
    assert_eq!(app.ok(&["revision"]), "Revision: 1\n");
}

#[test]
fn wfst_fr_00195_every_accepted_change_kind_raises_the_revision_by_one() {
    let app = App::new("callers_revision_kinds");
    every_change_kind(&app, "planner");
    assert_eq!(revision(&app), 20);
}

#[test]
fn wfst_fr_00195_import_raises_the_revision_by_one() {
    let app = App::new("callers_revision_import");
    let file = import_file(&app);
    accepted(&app, &["import", "--file", &file], "Import-1", "architect");
    assert_eq!(revision(&app), 1);
}

#[test]
fn wfst_fr_00195_replay_leaves_the_revision_unchanged() {
    let app = App::new("callers_revision_replay");
    one_story(&app);
    let args = with(&STORY_ADD, "Request-1", "planner");
    let first = app.ok(&strs(&args));
    assert_eq!(revision(&app), 2);
    let state = app.state_text();
    assert_eq!(app.ok(&strs(&args)), first);
    assert_eq!(revision(&app), 2);
    assert_eq!(app.state_text(), state);
    // A replay of an earlier request after a later change.
    app.ok(&strs(&with(
        &["story", "defer", "--id", "Story-9"],
        "Request-2",
        "planner",
    )));
    assert_eq!(revision(&app), 3);
    app.ok(&strs(&args));
    assert_eq!(revision(&app), 3);
}

#[test]
fn wfst_fr_00195_refusals_leave_the_revision_unchanged() {
    let app = App::new("callers_revision_refusal");
    one_story(&app);
    // 400, 404, 409, and 403 refusals.
    refused(
        &app,
        &with(
            &["story", "add", "--id", "Story-9", "--increment", "Inc 1"],
            "Request-1",
            "planner",
        ),
        400,
    );
    refused(
        &app,
        &with(
            &["story", "defer", "--id", "Story-8"],
            "Request-1",
            "planner",
        ),
        404,
    );
    refused(
        &app,
        &with(
            &["story", "add", "--id", "Story-1", "--increment", "Inc-1"],
            "Request-1",
            "planner",
        ),
        409,
    );
    refused(&app, &with(&STORY_ADD, "Request-1", "developer"), 403);
    // A request ID clash, 409.
    refused(&app, &with(&STORY_ADD, "Setup-1", "planner"), 409);
    assert_eq!(revision(&app), 1);
}

#[test]
fn wfst_fr_00195_read_only_commands_leave_the_revision_unchanged() {
    let app = App::new("callers_revision_read");
    every_change_kind(&app, "planner");
    let state = app.state_text();
    let report_text = fs::read_to_string(app.report()).unwrap();
    let before = revision(&app);
    for args in [
        &["next"][..],
        &["revision"],
        &["report"],
        &["task", "show", "--id", "Task-1"],
        &["story", "show", "--id", "Story-1"],
        &["answer", "find", "--item", "plan"],
        &["question", "list"],
        &[
            "finding",
            "find",
            "--location",
            "src/a.rs",
            "--text",
            "Synthetic finding",
        ],
        &["finding", "list"],
    ] {
        app.ok(args);
        assert_eq!(revision(&app), before, "{args:?}");
    }
    assert_eq!(app.state_text(), state);
    assert_eq!(fs::read_to_string(app.report()).unwrap(), report_text);
}

/// DD-003: the caller builds the request ID `<agent>-r<revision>`,
/// from the revision read just before the change.
#[test]
fn wfst_fr_00195_dd_003_request_id_from_the_revision() {
    let app = App::new("callers_dd_003");
    let id = format!("orchestrator-r{}", revision(&app));
    assert_eq!(id, "orchestrator-r0");
    let args = with(&STORY_ADD, &id, "orchestrator");
    let first = app.ok(&strs(&args));
    // A resend after a crash, with the ID built before the crash, replays the first run.
    assert_eq!(app.ok(&strs(&args)), first);
    // The next change reads the revision again and gets a new ID.
    let next = format!("orchestrator-r{}", revision(&app));
    assert_eq!(next, "orchestrator-r1");
    app.ok(&strs(&with(
        &["story", "defer", "--id", "Story-9"],
        &next,
        "orchestrator",
    )));
    // A second change sent with a stale ID clashes with the first, WFST-FR-00004.
    refused(
        &app,
        &with(
            &["story", "retire", "--id", "Story-9"],
            &next,
            "orchestrator",
        ),
        409,
    );
}

// WFST-FR-00197, WFST-FR-00198: the caller.

#[test]
fn wfst_fr_00197_change_without_by_is_400_and_changes_nothing() {
    let app = App::new("callers_missing_by");
    one_story(&app);
    // `App::run` adds `--by planner` only when `--by` is absent, so call `run` directly.
    let args: Vec<OsString> = STORY_ADD
        .iter()
        .copied()
        .chain(["--request", "Request-1", "--app", &app.app_arg()])
        .map(OsString::from)
        .collect();
    let state = app.state_text();
    let report_text = fs::read_to_string(app.report()).unwrap();
    let outcome = run(&args, TODAY);
    assert_refusal(&outcome, 400, &args);
    assert!(outcome.stderr.contains("--by"), "{}", outcome.stderr);
    assert_eq!(app.state_text(), state);
    assert_eq!(fs::read_to_string(app.report()).unwrap(), report_text);
    assert_eq!(revision(&app), 1);
}

#[test]
fn wfst_fr_00197_change_without_by_and_no_state_file_creates_nothing() {
    let app = App::new("callers_missing_by_empty");
    let args: Vec<OsString> = STORY_ADD
        .iter()
        .copied()
        .chain(["--request", "Request-1", "--app", &app.app_arg()])
        .map(OsString::from)
        .collect();
    assert_refusal(&run(&args, TODAY), 400, &args);
    assert_eq!(app.tree(), vec!["app", "app/docs"]);
}

#[test]
fn wfst_fr_00197_by_without_a_value_is_400() {
    let app = App::new("callers_by_no_value");
    one_story(&app);
    let args: Vec<OsString> = ["--app", &app.app_arg()]
        .into_iter()
        .chain(STORY_ADD)
        .chain(["--request", "Request-1", "--by"])
        .map(OsString::from)
        .collect();
    let state = app.state_text();
    assert_refusal(&run(&args, TODAY), 400, &args);
    assert_eq!(app.state_text(), state);
}

#[test]
fn wfst_fr_00197_empty_or_blank_caller_is_400_and_changes_nothing() {
    let app = App::new("callers_blank");
    one_story(&app);
    for by in BLANK_CALLERS {
        let stderr = refused(&app, &with(&STORY_ADD, "Request-1", by), 400);
        assert!(stderr.contains("--by"), "{by:?}: {stderr}");
        assert_eq!(stderr.lines().count(), 1, "{stderr:?}");
    }
    assert!(app.plan().request(&"Request-1".parse().unwrap()).is_none());
}

#[test]
fn wfst_fr_00197_blank_caller_on_an_empty_application_creates_nothing() {
    let app = App::new("callers_blank_empty");
    for by in BLANK_CALLERS {
        app.refused(&strs(&with(&STORY_ADD, "Request-1", by)), 400);
        assert_eq!(app.tree(), vec!["app", "app/docs"], "{by:?}");
    }
}

#[test]
fn wfst_fr_00197_blank_caller_is_400_on_every_change_kind() {
    let app = App::new("callers_blank_kinds");
    one_story(&app);
    let file = import_file(&app);
    for args in change_kinds(&file) {
        refused(&app, &with(&args, "Request-1", ""), 400);
        refused(&app, &with(&args, "Request-1", " \t"), 400);
    }
}

#[test]
fn wfst_fr_00198_disallowed_callers_are_403_and_change_nothing() {
    let app = App::new("callers_refused");
    one_story(&app);
    for by in REFUSED_CALLERS {
        let stderr = refused(&app, &with(&STORY_ADD, "Request-1", by), 403);
        assert!(stderr.starts_with("403 Forbidden: "), "{stderr}");
        assert_eq!(stderr.lines().count(), 1, "{stderr}");
    }
    assert!(app.plan().request(&"Request-1".parse().unwrap()).is_none());
}

#[test]
fn wfst_fr_00198_disallowed_caller_on_an_empty_application_creates_nothing() {
    let app = App::new("callers_refused_empty");
    for by in ["developer", "tester", "reviewer", "Planner"] {
        let args = with(&STORY_ADD, "Request-1", by);
        app.refused(&strs(&args), 403);
        assert_eq!(app.tree(), vec!["app", "app/docs"], "{by:?}");
    }
}

#[test]
fn wfst_fr_00198_disallowed_caller_is_403_on_every_change_kind() {
    let app = App::new("callers_refused_kinds");
    one_story(&app);
    let file = import_file(&app);
    for args in change_kinds(&file) {
        for by in ["developer", "tester", "reviewer"] {
            refused(&app, &with(&args, "Request-1", by), 403);
        }
    }
    assert_eq!(revision(&app), 1);
}

/// One command of each of the 16 change kinds, without `--request` and `--by`.
fn change_kinds(file: &str) -> Vec<Vec<&str>> {
    [
        &STORY_ADD[..],
        &["story", "defer", "--id", "Story-1"],
        &["story", "retire", "--id", "Story-1"],
        &[
            "story",
            "bring-back",
            "--id",
            "Story-1",
            "--increment",
            "Inc-1",
        ],
        &["story", "reopen", "--id", "Story-1"],
        &[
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
        ],
        &["task", "update", "--id", "Task-1", "--clear-depends"],
        &["task", "state", "--id", "Task-1", "--to", "in-progress"],
        &[
            "acceptance",
            "record",
            "--story",
            "Story-1",
            "--result",
            "passed",
        ],
        &[
            "question",
            "add",
            "--id",
            "Q-1",
            "--item",
            "Story-1",
            "--text",
            "Why?",
            "--default",
            "yes",
        ],
        &[
            "answer",
            "record",
            "--item",
            "plan",
            "--agent",
            "orchestrator",
            "--question",
            "Approve?",
            "--answer",
            "Yes.",
            "--approves-plan",
        ],
        &["req", "status", "--id", "Req-1", "--status", "approved"],
        &[
            "finding",
            "record",
            "--agent",
            "tester",
            "--item",
            "Story-1",
            "--location",
            "src/a.rs",
            "--text",
            "Synthetic",
        ],
        &["finding", "close", "--id", "Finding-1", "--reason", "Fixed"],
        &["finding", "reopen", "--id", "Finding-1", "--reason", "Back"],
        &["import", "--file", file],
    ]
    .into_iter()
    .map(<[&str]>::to_vec)
    .collect()
}

#[test]
fn wfst_fr_00198_each_allowed_caller_is_accepted_on_every_change_kind() {
    for by in CALLERS {
        let app = App::new(&format!("callers_allowed_{by}"));
        every_change_kind(&app, by);
        let logged = request_records(&app);
        assert_eq!(logged, 20, "{by}");
        app.assert_report_current();
        // `--by` is part of the logged command, DD-003.
        let state = app.state_text();
        let expected = format!("--by,{by}");
        let records: Vec<&str> = state
            .lines()
            .filter(|line| line.starts_with("request\t"))
            .collect();
        assert_eq!(records.len(), 20);
        for record in records {
            assert!(record.contains(&expected), "{record}");
        }
    }
}

#[test]
fn wfst_fr_00198_each_allowed_caller_may_import() {
    for by in CALLERS {
        let app = App::new(&format!("callers_import_{by}"));
        let file = import_file(&app);
        accepted(&app, &["import", "--file", &file], "Import-1", by);
    }
}

#[test]
fn wfst_fr_00198_refusal_repeats_the_caller_cut() {
    let app = App::new("callers_refused_shown");
    one_story(&app);
    let long = "x".repeat(200);
    let stderr = refused(&app, &with(&STORY_ADD, "Request-1", &long), 403);
    assert!(
        stderr.contains(&format!("'{}...'", "x".repeat(64))),
        "{stderr}"
    );
    assert!(!stderr.contains(&"x".repeat(65)), "{stderr}");
}

#[test]
fn wfst_fr_00198_replay_with_another_caller_is_409() {
    let app = App::new("callers_replay_other");
    one_story(&app);
    app.ok(&strs(&with(&STORY_ADD, "Request-1", "planner")));
    let state = app.state_text();
    for by in ["orchestrator", "architect"] {
        refused(&app, &with(&STORY_ADD, "Request-1", by), 409);
    }
    // A disallowed caller is refused before the request log is read.
    refused(&app, &with(&STORY_ADD, "Request-1", "developer"), 403);
    // The same caller with `--by` in another place is another normalized command.
    let mut moved: Vec<String> = vec![
        "story".into(),
        "add".into(),
        "--by".into(),
        "planner".into(),
    ];
    moved.extend(
        [
            "--id",
            "Story-9",
            "--increment",
            "Inc-1",
            "--request",
            "Request-1",
        ]
        .map(str::to_owned),
    );
    refused(&app, &moved, 409);
    assert_eq!(app.state_text(), state);
}

#[test]
fn wfst_fr_00197_by_twice_is_400() {
    let app = App::new("callers_by_twice");
    one_story(&app);
    for second in ["planner", "developer"] {
        let mut args = with(&STORY_ADD, "Request-1", "planner");
        args.extend(["--by".to_owned(), second.to_owned()]);
        refused(&app, &args, 400);
    }
}

// WFST-AR-00056 and WFST-AR-00116: read-only commands take no caller.

#[test]
fn wfst_ar_00056_by_on_a_read_only_command_is_an_unknown_flag() {
    let app = App::new("callers_read_by");
    one_story(&app);
    for args in [
        &["next"][..],
        &["revision"],
        &["report"],
        &["task", "show", "--id", "Task-1"],
        &["story", "show", "--id", "Story-1"],
        &["answer", "find", "--item", "plan"],
        &["question", "list"],
        &["finding", "find", "--location", "a", "--text", "b"],
        &["finding", "list"],
    ] {
        for by in ["planner", "developer"] {
            let mut all = args.to_vec();
            all.extend(["--by", by]);
            let stderr = app.refused(&all, 400).stderr;
            assert!(stderr.contains("--by"), "{stderr}");
        }
    }
}

#[test]
fn wfst_ar_00116_revision_takes_no_request_and_no_other_flag() {
    let app = App::new("callers_revision_flags");
    one_story(&app);
    app.refused(&["revision", "--request", "Request-1"], 400);
    app.refused(&["revision", "--id", "Story-1"], 400);
    app.refused(&["revision", "extra"], 400);
}

#[test]
fn wfst_ar_00116_read_only_commands_need_no_caller() {
    let app = App::new("callers_read_ok");
    every_change_kind(&app, "architect");
    for args in [
        &["next"][..],
        &["revision"],
        &["report"],
        &["task", "show", "--id", "Task-1"],
        &["story", "show", "--id", "Story-1"],
        &["answer", "find", "--item", "plan"],
        &["question", "list"],
        &[
            "finding",
            "find",
            "--location",
            "src/a.rs",
            "--text",
            "Synthetic finding",
        ],
        &["finding", "list"],
    ] {
        app.ok(args);
    }
}

// WFST-AR-00118, with WFST-AR-00073, WFST-AR-00117, and WFST-FR-00197: the refusal order.

/// Runs a command with its own `--app`, and checks the refusal.
fn refused_at(app_dir: &str, args: &[String], status: u16) -> String {
    let mut all = args.to_vec();
    all.extend(["--app".to_owned(), app_dir.to_owned()]);
    let os: Vec<OsString> = all.iter().map(OsString::from).collect();
    let outcome = run(&os, TODAY);
    assert_refusal(&outcome, status, &all);
    outcome.stderr
}

/// Writes a state file that the reader refuses, 422.
/// Runs a refused change on a broken state file, where `revision` is refused too,
/// and checks that both files are unchanged.
fn refused_broken(app: &App, args: &[String], status: u16) -> String {
    app.refused(&strs(args), status).stderr
}

fn break_state_file(app: &App) {
    let mut text = app.state_text();
    text.push_str("no such record\n");
    fs::write(app.state(), text).unwrap();
}

#[test]
fn wfst_ar_00118_argument_shape_before_the_caller() {
    let app = App::new("callers_order_shape");
    one_story(&app);
    let developer = |args: &[&str]| with(args, "Request-1", "developer");
    // Missing `--request` with a disallowed caller.
    let mut no_request: Vec<String> = STORY_ADD.map(str::to_owned).to_vec();
    no_request.extend(["--by".to_owned(), "developer".to_owned()]);
    let stderr = refused(&app, &no_request, 400);
    assert!(stderr.contains("--request"), "{stderr}");
    // A malformed request ID with a disallowed caller.
    refused(&app, &with(&STORY_ADD, "Request 1", "developer"), 400);
    // Missing `--request` and `--by`: the message names the request ID.
    let stderr = refused(&app, &STORY_ADD.map(str::to_owned), 400);
    assert!(stderr.contains("--request"), "{stderr}");
    // An unknown flag, a repeated flag, a missing flag, and an unknown command.
    let mut unknown = developer(&STORY_ADD);
    unknown.extend(["--colour".to_owned(), "red".to_owned()]);
    refused(&app, &unknown, 400);
    let mut repeated = developer(&STORY_ADD);
    repeated.extend(["--id".to_owned(), "Story-8".to_owned()]);
    refused(&app, &repeated, 400);
    refused(&app, &developer(&["story", "add", "--id", "Story-9"]), 400);
    refused(
        &app,
        &developer(&["story", "explode", "--id", "Story-9"]),
        400,
    );
    // A flag without a value, after a disallowed caller.
    let mut no_value = developer(&STORY_ADD);
    no_value.push("--depends".to_owned());
    let os: Vec<OsString> = ["--app", &app.app_arg()]
        .into_iter()
        .map(str::to_owned)
        .chain(no_value)
        .map(OsString::from)
        .collect();
    assert_refusal(&run(&os, TODAY), 400, &os);
}

#[test]
fn wfst_ar_00118_unloggable_argument_before_the_caller() {
    let app = App::new("callers_order_unloggable");
    one_story(&app);
    for id in ["Story-9\u{202e}", "Story-9\u{1b}[31m", "Story-9\u{7}"] {
        let args = ["story", "add", "--id", id, "--increment", "Inc-1"];
        for by in ["developer", "planner"] {
            let stderr = refused(&app, &with(&args, "Request-1", by), 400);
            assert_one_safe_line(&stderr);
        }
    }
    // An unloggable text value, not an ID.
    let finding = [
        "finding",
        "record",
        "--agent",
        "tester",
        "--item",
        "Story-1",
        "--location",
        "src/a.rs",
        "--text",
        "Token\u{202e}gol",
    ];
    refused(&app, &with(&finding, "Request-1", "developer"), 400);
    // A control character in a question.
    let answer = [
        "answer",
        "record",
        "--item",
        "plan",
        "--agent",
        "orchestrator",
        "--question",
        "Approve\u{1b}[31m?",
        "--answer",
        "Yes.",
    ];
    for by in ["developer", "reviewer"] {
        let stderr = refused(&app, &with(&answer, "Request-1", by), 400);
        assert!(stderr.contains("cannot be logged"), "{stderr:?}");
        assert_one_safe_line(&stderr);
    }
    // A line feed and a tab can be logged, so they reach the caller check.
    let mut line_feed = STORY_ADD.to_vec();
    line_feed[3] = "Story-9\n";
    refused(&app, &with(&line_feed, "Request-1", "developer"), 403);
}

#[test]
fn wfst_ar_00118_wfst_fr_00198_unloggable_caller_is_400_on_one_safe_line() {
    let app = App::new("callers_unloggable_caller");
    one_story(&app);
    for by in ["dev\u{1b}[31mloper", "developer\u{202e}", "planner\u{202e}"] {
        let stderr = refused(&app, &with(&STORY_ADD, "Request-1", by), 400);
        assert!(stderr.contains("cannot be logged"), "{stderr:?}");
        assert_one_safe_line(&stderr);
    }
}

#[test]
fn wfst_fr_00198_caller_with_a_line_feed_or_tab_is_403_on_one_safe_line() {
    let app = App::new("callers_caller_line_feed");
    one_story(&app);
    for by in ["dev\nloper", "planner\n", "dev\tloper"] {
        let stderr = refused(&app, &with(&STORY_ADD, "Request-1", by), 403);
        assert_one_safe_line(&stderr);
    }
}

/// A refusal is one line without control characters or U+202E, WFST-AR-00098.
fn assert_one_safe_line(stderr: &str) {
    assert_eq!(stderr.lines().count(), 1, "{stderr:?}");
    assert!(
        !stderr
            .trim_end_matches('\n')
            .chars()
            .any(|c| c.is_control() || c == '\u{202e}'),
        "{stderr:?}"
    );
}

#[test]
fn wfst_ar_00118_wfst_ar_00073_empty_application_directory_before_the_caller() {
    let app = App::new("callers_order_empty_app");
    for by in ["developer", "Planner", "planner"] {
        let stderr = refused_at("", &with(&STORY_ADD, "Request-1", by), 400);
        assert!(stderr.contains("--app"), "{by}: {stderr}");
    }
    // A blank caller and an empty application directory are both shape errors.
    refused_at("", &with(&STORY_ADD, "Request-1", " "), 400);
    assert_eq!(app.tree(), vec!["app", "app/docs"]);
}

#[test]
fn wfst_ar_00118_wfst_fr_00197_blank_caller_before_values_items_and_files() {
    let app = App::new("callers_order_blank");
    one_story(&app);
    for args in [
        &["story", "add", "--id", "Story 9", "--increment", "Inc-1"][..],
        &["story", "defer", "--id", "Story-8"],
        &["story", "add", "--id", "Story-1", "--increment", "Inc-1"],
    ] {
        refused(&app, &with(args, "Request-1", ""), 400);
    }
    refused(&app, &with(&STORY_ADD, "Setup-1", "\t"), 400);
    let missing = app.root.join("missing").display().to_string();
    refused_at(&missing, &with(&STORY_ADD, "Request-1", " "), 400);
}

#[test]
fn wfst_ar_00118_caller_before_values_paths_items_state_file_and_rules() {
    let app = App::new("callers_order_caller");
    one_story(&app);
    for args in [
        // A malformed value, an unknown item, an ID clash.
        &["story", "add", "--id", "Story 9", "--increment", "Inc-1"][..],
        &[
            "task",
            "add",
            "--id",
            "Task-1",
            "--story",
            "Story-1",
            "--kind",
            "bogus",
            "--increment",
            "Inc-1",
        ],
        &["story", "defer", "--id", "Story-8"],
        &["story", "add", "--id", "Story-1", "--increment", "Inc-1"],
    ] {
        refused(&app, &with(args, "Request-1", "developer"), 403);
    }
    // A request ID clash.
    refused(&app, &with(&STORY_ADD, "Setup-1", "developer"), 403);
    // A missing application directory: no file is read or created.
    let missing = app.root.join("missing");
    refused_at(
        &missing.display().to_string(),
        &with(&STORY_ADD, "Request-1", "developer"),
        403,
    );
    assert!(!missing.exists());
    // A broken state file.
    break_state_file(&app);
    refused_broken(&app, &with(&STORY_ADD, "Request-1", "developer"), 403);
}

#[test]
fn wfst_ar_00118_malformed_request_id_before_the_path() {
    let app = App::new("callers_order_request_path");
    let missing = app.root.join("missing").display().to_string();
    refused_at(&missing, &with(&STORY_ADD, "Request 1", "planner"), 400);
}

#[test]
fn wfst_ar_00118_malformed_request_id_before_the_state_file() {
    let app = App::new("callers_order_request_state");
    one_story(&app);
    break_state_file(&app);
    refused_broken(&app, &with(&STORY_ADD, "Request 1", "planner"), 400);
    // A well-formed command on a broken state file.
    refused_broken(&app, &with(&STORY_ADD, "Request-1", "planner"), 422);
}

#[test]
fn wfst_ar_00118_path_before_values() {
    let app = App::new("callers_order_path_values");
    let missing = app.root.join("missing");
    let missing_arg = missing.display().to_string();
    for args in [
        with(
            &["story", "add", "--id", "Story 9", "--increment", "Inc-1"],
            "Request-1",
            "planner",
        ),
        with(&TASK_ADD_BAD_KIND, "Request-1", "planner"),
        ["task", "show", "--id", "Task 1"]
            .map(str::to_owned)
            .to_vec(),
    ] {
        refused_at(&missing_arg, &args, 404);
    }
    assert!(!missing.exists());
}

#[test]
fn wfst_ar_00118_symbolic_link_before_values() {
    let linked = linked_docs("callers_order_link_values");
    linked.refused(
        &strs(&with(
            &["story", "add", "--id", "Story 9", "--increment", "Inc-1"],
            "Request-1",
            "planner",
        )),
        403,
    );
    linked.refused(&["task", "show", "--id", "Task 1"], 403);
}

#[test]
fn wfst_ar_00118_state_file_before_values() {
    let app = App::new("callers_order_state_values");
    one_story(&app);
    break_state_file(&app);
    refused_broken(
        &app,
        &with(
            &["story", "add", "--id", "Story 9", "--increment", "Inc-1"],
            "Request-1",
            "planner",
        ),
        422,
    );
    app.refused(&["task", "show", "--id", "Task 1"], 422);
}

#[test]
fn wfst_ar_00118_malformed_value_before_items_and_rules() {
    let app = App::new("callers_order_value_items");
    one_story(&app);
    // With an unknown story, 404, and with a used story ID, 409: the values come first.
    let mut unknown_story = TASK_ADD_BAD_KIND.to_vec();
    unknown_story[5] = "Story-8";
    refused(&app, &with(&unknown_story, "Request-1", "planner"), 400);
    refused(
        &app,
        &with(
            &["story", "add", "--id", "Story-1", "--increment", "Inc 1"],
            "Request-1",
            "planner",
        ),
        400,
    );
}

#[test]
fn wfst_ar_00118_request_id_clash_before_values() {
    let app = App::new("callers_order_clash_values");
    one_story(&app);
    refused(
        &app,
        &with(
            &["story", "add", "--id", "Story-9", "--increment", "Inc 1"],
            "Setup-1",
            "planner",
        ),
        409,
    );
}

#[test]
fn wfst_ar_00118_path_before_items() {
    let linked = linked_docs("callers_order_path_items");
    linked.refused(
        &strs(&with(
            &["story", "defer", "--id", "Story-8"],
            "Request-1",
            "planner",
        )),
        403,
    );
    linked.refused(&["story", "show", "--id", "Story-8"], 403);
}

/// Items and rules come in the order each command checks them, so only the refusal
/// is checked: a used task ID with an unknown story changes nothing.
#[test]
fn wfst_ar_00118_used_task_id_with_unknown_story_is_refused() {
    let app = App::new("callers_order_items_rules");
    one_story(&app);
    let mut task_add = TASK_ADD_BAD_KIND.to_vec();
    task_add[7] = "story";
    accepted(&app, &task_add, "Setup-2", "planner");
    task_add[5] = "Story-8";
    let before = revision(&app);
    let state = app.state_text();
    let outcome = app.run(&strs(&with(&task_add, "Request-1", "planner")));
    assert_eq!(outcome.exit, 4, "{}", outcome.stderr);
    assert!(
        outcome.stderr.starts_with("404 Not Found: ")
            || outcome.stderr.starts_with("409 Conflict: "),
        "{}",
        outcome.stderr
    );
    assert_eq!(app.state_text(), state);
    assert_eq!(revision(&app), before);
}

#[test]
fn wfst_ar_00118_state_file_before_rules() {
    let app = App::new("callers_order_state_rules");
    one_story(&app);
    break_state_file(&app);
    // A used story ID and a used request ID on a broken state file.
    refused_broken(
        &app,
        &with(
            &["story", "add", "--id", "Story-1", "--increment", "Inc-1"],
            "Request-1",
            "planner",
        ),
        422,
    );
    refused_broken(&app, &with(&STORY_ADD, "Setup-1", "planner"), 422);
}

/// `task add` for Task-1 in Story-1 with a malformed kind.
const TASK_ADD_BAD_KIND: [&str; 10] = [
    "task",
    "add",
    "--id",
    "Task-1",
    "--story",
    "Story-1",
    "--kind",
    "bogus",
    "--increment",
    "Inc-1",
];

/// An application whose `docs` directory is a symbolic link to a directory, 403.
fn linked_docs(test: &str) -> App {
    let linked = App::bare(test);
    fs::create_dir_all(linked.root.join("real")).unwrap();
    fs::create_dir_all(linked.path()).unwrap();
    std::os::unix::fs::symlink(linked.root.join("real"), linked.docs()).unwrap();
    linked
}

// DD-011: the help text.

#[test]
fn wfst_ar_00116_help_lists_revision_and_the_caller_flag() {
    let help = run(&[OsString::from("help")], TODAY);
    assert_eq!(help.exit, 0, "{}", help.stderr);
    let lines: Vec<&str> = help.stdout.lines().collect();
    assert!(
        lines.contains(&"  planstatemachine revision --app <application directory>"),
        "{}",
        help.stdout
    );
    let by = "--request <request ID> --by orchestrator|planner|architect";
    let read = help
        .stdout
        .split("Commands that read the state")
        .nth(1)
        .and_then(|rest| rest.split("Commands that change the state").next())
        .unwrap();
    assert!(!read.contains("--by"), "{read}");
    let mut changing = 0;
    for line in &lines {
        if line.contains("--request <request ID>") && line.starts_with("  planstatemachine ") {
            assert!(line.contains(by), "{line}");
            changing += 1;
        }
    }
    assert_eq!(changing, 16, "{}", help.stdout);
    let one = run(&["help", "revision"].map(OsString::from), TODAY);
    assert_eq!(one.exit, 0, "{}", one.stderr);
    assert_eq!(
        one.stdout,
        "  planstatemachine revision --app <application directory>\n"
    );
}

/// The number of request records in the saved state file, counted from its text.
fn request_records(app: &App) -> usize {
    app.state_text()
        .lines()
        .filter(|line| line.starts_with("request\t"))
        .count()
}
