//! The command line, through `devtools::cli::run` with a fixed date.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`:
//! WFST-AR-00004, WFST-AR-00006, WFST-AR-00008, WFST-AR-00009,
//! WFST-AR-00050 to WFST-AR-00062, WFST-AR-00064, WFST-AR-00065,
//! WFST-AR-00068, WFST-AR-00069, WFST-AR-00093, WFST-AR-00116, WFST-AR-00117,
//! WFST-AR-00159, WFST-AR-00160, WFST-AR-00162, WFST-AR-00164, WFST-AR-00174,
//! WFST-FR-00002, WFST-FR-00086,
//! WFST-FR-00130 to WFST-FR-00142,
//! and the command-level parts of WFST-AR-00013, WFST-AR-00014, and WFST-AR-00018.
//! The request log is tested in `tests/command_replay.rs`,
//! and the real binary in `tests/command_binary.rs`.
//! Each test name starts with the requirement ID it verifies.
//! Tests marked `ignore` prove an open defect; run them with `cargo test -- --ignored`.
//! All data is synthetic.

mod cli_support;

use std::ffi::OsString;
use std::fs;
use std::os::unix::ffi::OsStringExt;
use std::os::unix::fs::symlink;
use std::process::Command;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use cli_support::{
    App, TODAY, approved_plan, assert_refusal, assert_sync_can_fail, docs_still_readable,
    run_with_failed_sync,
};
use devtools::cli::run;
use devtools::report;

/// Req-1 approved, Req-2 draft, Story-1 and Story-2 in Inc-1,
/// Task-1 and Task-2 of Story-1 where Task-2 depends on Task-1,
/// and the pending question Q-1 about Task-1; the plan is not approved.
fn fixture(app: &App) {
    app.change(&["req", "status", "--id", "Req-1", "--status", "draft"]);
    app.change(&["req", "status", "--id", "Req-1", "--status", "approved"]);
    app.change(&["req", "status", "--id", "Req-2", "--status", "draft"]);
    app.change(&["story", "add", "--id", "Story-1", "--increment", "Inc-1"]);
    app.change(&["story", "add", "--id", "Story-2", "--increment", "Inc-1"]);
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
        "--done-when",
        "Criterion-1",
    ]);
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
        "--depends",
        "Task-1",
    ]);
    app.change(&[
        "question",
        "add",
        "--id",
        "Q-1",
        "--item",
        "Task-1",
        "--text",
        "Go on?",
        "--option",
        "yes",
        "--option",
        "no",
        "--default",
        "yes",
    ]);
}

struct Case {
    name: &'static str,
    setup: &'static [&'static [&'static str]],
    args: &'static [&'static str],
    status: u16,
}

const R: &str = "--request";

/// One refusal per refusal kind of `src/refusal.rs`, and per argument rule of DD-010.
const STATUS_CASES: &[Case] = &[
    // 400 Bad Request: invalid arguments.
    Case {
        name: "invalid identifier",
        setup: &[],
        args: &[
            "story",
            "add",
            "--id",
            "-bad",
            "--increment",
            "Inc-1",
            R,
            "Probe-1",
            "--by",
            "planner",
        ],
        status: 400,
    },
    Case {
        name: "invalid text",
        setup: &[],
        args: &[
            "task", "state", "--id", "Task-1", "--to", "waiting", "--reason", "   ", R, "Probe-1",
        ],
        status: 400,
    },
    Case {
        name: "unknown task kind",
        setup: &[],
        args: &[
            "task",
            "add",
            "--id",
            "Task-3",
            "--story",
            "Story-1",
            "--kind",
            "chore",
            "--increment",
            "Inc-1",
            "--done-when",
            "Criterion-1",
            R,
            "Probe-1",
            "--by",
            "planner",
        ],
        status: 400,
    },
    Case {
        name: "unknown task state",
        setup: &[],
        args: &[
            "task", "state", "--id", "Task-1", "--to", "finished", R, "Probe-1",
        ],
        status: 400,
    },
    Case {
        name: "unknown requirement status",
        setup: &[],
        args: &[
            "req", "status", "--id", "Req-3", "--status", "final", R, "Probe-1",
        ],
        status: 400,
    },
    Case {
        name: "duplicate list entry",
        setup: &[],
        args: &[
            "story",
            "add",
            "--id",
            "Story-3",
            "--increment",
            "Inc-1",
            "--depends",
            "Story-1",
            "--depends",
            "Story-1",
            R,
            "Probe-1",
            "--by",
            "planner",
        ],
        status: 400,
    },
    Case {
        name: "reserved ID plan",
        setup: &[],
        args: &[
            "story",
            "add",
            "--id",
            "plan",
            "--increment",
            "Inc-1",
            R,
            "Probe-1",
            "--by",
            "planner",
        ],
        status: 400,
    },
    Case {
        name: "approval marker not about plan",
        setup: &[],
        args: &[
            "answer",
            "record",
            "--item",
            "Story-1",
            "--agent",
            "orchestrator",
            "--question",
            "Q?",
            "--answer",
            "A.",
            "--approves-plan",
            R,
            "Probe-1",
            "--by",
            "planner",
        ],
        status: 400,
    },
    Case {
        name: "question without options",
        setup: &[],
        args: &[
            "question",
            "add",
            "--id",
            "Q-2",
            "--item",
            "Task-1",
            "--text",
            "T?",
            "--default",
            "yes",
            R,
            "Probe-1",
            "--by",
            "planner",
        ],
        status: 400,
    },
    Case {
        name: "default not an option",
        setup: &[],
        args: &[
            "question",
            "add",
            "--id",
            "Q-2",
            "--item",
            "Task-1",
            "--text",
            "T?",
            "--option",
            "yes",
            "--default",
            "maybe",
            R,
            "Probe-1",
            "--by",
            "planner",
        ],
        status: 400,
    },
    Case {
        name: "acceptance result not passed or failed",
        setup: &[],
        args: &[
            "acceptance",
            "record",
            "--story",
            "Story-2",
            "--result",
            "maybe",
            R,
            "Probe-1",
            "--by",
            "planner",
        ],
        status: 400,
    },
    // 404 Not Found: a named item that does not exist.
    Case {
        name: "unknown story",
        setup: &[],
        args: &["story", "defer", "--id", "Story-9", R, "Probe-1"],
        status: 404,
    },
    Case {
        name: "unknown task",
        setup: &[],
        args: &[
            "task", "state", "--id", "Task-9", "--to", "retired", R, "Probe-1",
        ],
        status: 404,
    },
    Case {
        name: "unknown covered requirement",
        setup: &[],
        args: &[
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
            "Criterion-1",
            "--covers",
            "Req-9",
            R,
            "Probe-1",
            "--by",
            "planner",
        ],
        status: 404,
    },
    Case {
        name: "unknown story dependency",
        setup: &[],
        args: &[
            "story",
            "add",
            "--id",
            "Story-3",
            "--increment",
            "Inc-1",
            "--depends",
            "Story-9",
            R,
            "Probe-1",
            "--by",
            "planner",
        ],
        status: 404,
    },
    Case {
        name: "unknown task dependency",
        setup: &[],
        args: &[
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
            "Criterion-1",
            "--depends",
            "Task-9",
            R,
            "Probe-1",
            "--by",
            "planner",
        ],
        status: 404,
    },
    Case {
        name: "unknown story of a new task",
        setup: &[],
        args: &[
            "task",
            "add",
            "--id",
            "Task-3",
            "--story",
            "Story-9",
            "--kind",
            "story",
            "--increment",
            "Inc-1",
            "--done-when",
            "Criterion-1",
            R,
            "Probe-1",
            "--by",
            "planner",
        ],
        status: 404,
    },
    Case {
        name: "unknown pending question",
        setup: &[],
        args: &[
            "answer",
            "record",
            "--item",
            "Task-1",
            "--agent",
            "orchestrator",
            "--question",
            "Q?",
            "--answer",
            "A.",
            "--question-id",
            "Q-9",
            R,
            "Probe-1",
            "--by",
            "planner",
        ],
        status: 404,
    },
    Case {
        name: "unknown replacement requirement",
        setup: &[],
        args: &[
            "req",
            "status",
            "--id",
            "Req-1",
            "--status",
            "superseded",
            "--replaced-by",
            "Req-9",
            R,
            "Probe-1",
            "--by",
            "planner",
        ],
        status: 404,
    },
    Case {
        name: "unknown story shown",
        setup: &[],
        args: &["story", "show", "--id", "Story-9"],
        status: 404,
    },
    Case {
        name: "unknown task shown",
        setup: &[],
        args: &["task", "show", "--id", "Task-9"],
        status: 404,
    },
    // 409 Conflict: a rule of the state machine.
    Case {
        name: "story already exists",
        setup: &[],
        args: &[
            "story",
            "add",
            "--id",
            "Story-1",
            "--increment",
            "Inc-1",
            R,
            "Probe-1",
            "--by",
            "planner",
        ],
        status: 409,
    },
    Case {
        name: "task already exists",
        setup: &[],
        args: &[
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
            R,
            "Probe-1",
            "--by",
            "planner",
        ],
        status: 409,
    },
    Case {
        name: "dependency on retired task",
        setup: &[&["task", "state", "--id", "Task-2", "--to", "retired"]],
        args: &[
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
            "Criterion-1",
            "--depends",
            "Task-2",
            R,
            "Probe-1",
            "--by",
            "planner",
        ],
        status: 409,
    },
    Case {
        name: "requirement replaced by itself",
        setup: &[],
        args: &[
            "req",
            "status",
            "--id",
            "Req-1",
            "--status",
            "superseded",
            "--replaced-by",
            "Req-1",
            R,
            "Probe-1",
            "--by",
            "planner",
        ],
        status: 409,
    },
    Case {
        name: "ID used by another kind",
        setup: &[],
        args: &[
            "story",
            "add",
            "--id",
            "Task-1",
            "--increment",
            "Inc-1",
            R,
            "Probe-1",
            "--by",
            "planner",
        ],
        status: 409,
    },
    Case {
        name: "question ID already used",
        setup: &[],
        args: &[
            "question",
            "add",
            "--id",
            "Q-1",
            "--item",
            "Task-1",
            "--text",
            "T?",
            "--option",
            "yes",
            "--default",
            "yes",
            R,
            "Probe-1",
            "--by",
            "planner",
        ],
        status: 409,
    },
    Case {
        name: "item key differs from question",
        setup: &[],
        args: &[
            "answer",
            "record",
            "--item",
            "Story-1",
            "--agent",
            "orchestrator",
            "--question",
            "Q?",
            "--answer",
            "A.",
            "--question-id",
            "Q-1",
            R,
            "Probe-1",
            "--by",
            "planner",
        ],
        status: 409,
    },
    Case {
        name: "task for a deferred story",
        setup: &[&["story", "defer", "--id", "Story-2"]],
        args: &[
            "task",
            "add",
            "--id",
            "Task-3",
            "--story",
            "Story-2",
            "--kind",
            "story",
            "--increment",
            "Inc-1",
            "--done-when",
            "Criterion-1",
            R,
            "Probe-1",
            "--by",
            "planner",
        ],
        status: 409,
    },
    Case {
        name: "story already retired",
        setup: &[&["story", "retire", "--id", "Story-2"]],
        args: &["story", "retire", "--id", "Story-2", R, "Probe-1"],
        status: 409,
    },
    Case {
        name: "bring back a story that is not deferred",
        setup: &[],
        args: &[
            "story",
            "bring-back",
            "--id",
            "Story-1",
            "--increment",
            "Inc-2",
            R,
            "Probe-1",
            "--by",
            "planner",
        ],
        status: 409,
    },
    Case {
        name: "acceptance of a story not ready",
        setup: &[],
        args: &[
            "acceptance",
            "record",
            "--story",
            "Story-1",
            "--result",
            "passed",
            R,
            "Probe-1",
            "--by",
            "planner",
        ],
        status: 409,
    },
    Case {
        name: "covered requirement not approved",
        setup: &[],
        args: &[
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
            "Criterion-1",
            "--covers",
            "Req-2",
            R,
            "Probe-1",
            "--by",
            "planner",
        ],
        status: 409,
    },
    Case {
        name: "transition not allowed",
        setup: &[],
        args: &[
            "task", "state", "--id", "Task-1", "--to", "done", R, "Probe-1",
        ],
        status: 409,
    },
    Case {
        name: "dependency not done",
        setup: &[&[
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
        ]],
        args: &[
            "task",
            "state",
            "--id",
            "Task-2",
            "--to",
            "in-progress",
            R,
            "Probe-1",
            "--by",
            "planner",
        ],
        status: 409,
    },
    Case {
        name: "plan not approved",
        setup: &[],
        args: &[
            "task",
            "state",
            "--id",
            "Task-1",
            "--to",
            "in-progress",
            R,
            "Probe-1",
            "--by",
            "planner",
        ],
        status: 409,
    },
    Case {
        name: "wait reason missing",
        setup: &[],
        args: &[
            "task", "state", "--id", "Task-1", "--to", "waiting", R, "Probe-1",
        ],
        status: 409,
    },
    Case {
        name: "wait reason not allowed",
        setup: &[],
        args: &[
            "task", "state", "--id", "Task-1", "--to", "retired", "--reason", "Why", R, "Probe-1",
        ],
        status: 409,
    },
    Case {
        name: "replacement missing",
        setup: &[],
        args: &[
            "req",
            "status",
            "--id",
            "Req-2",
            "--status",
            "superseded",
            R,
            "Probe-1",
            "--by",
            "planner",
        ],
        status: 409,
    },
    Case {
        name: "requirement status change not allowed",
        setup: &[],
        args: &[
            "req", "status", "--id", "Req-3", "--status", "approved", R, "Probe-1", "--by",
            "planner",
        ],
        status: 409,
    },
    Case {
        name: "replacement not allowed",
        setup: &[],
        args: &[
            "req",
            "status",
            "--id",
            "Req-2",
            "--status",
            "approved",
            "--replaced-by",
            "Req-1",
            R,
            "Probe-1",
            "--by",
            "planner",
        ],
        status: 409,
    },
    Case {
        name: "replacement not approved",
        setup: &[&["req", "status", "--id", "Req-3", "--status", "draft"]],
        args: &[
            "req",
            "status",
            "--id",
            "Req-1",
            "--status",
            "superseded",
            "--replaced-by",
            "Req-3",
            R,
            "Probe-1",
            "--by",
            "planner",
        ],
        status: 409,
    },
];

#[test]
fn wfst_ar_00117_each_refusal_kind_maps_to_its_status() {
    for (index, case) in STATUS_CASES.iter().enumerate() {
        let app = App::new(&format!("status_{index}"));
        fixture(&app);
        for setup in case.setup {
            app.change(setup);
        }
        let outcome = app.refused(case.args, case.status);
        assert!(
            outcome.stderr.lines().count() == 1,
            "{}: {:?}",
            case.name,
            outcome.stderr
        );
    }
}

/// Regression test for Defect-6:
/// a task increment that no story names is an item that does not exist,
/// so the tool answers 404, DD-010 and WFST-AR-00117.
#[test]
fn wfst_ar_00117_unknown_increment_of_a_new_task_is_not_found() {
    let app = App::new("status_unknown_increment");
    fixture(&app);
    app.refused(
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
            "--done-when",
            "Criterion-1",
            R,
            "Probe-1",
            "--by",
            "planner",
        ],
        404,
    );
}

// WFST-AR-00117 and WFST-AR-00009: file system refusals.

#[test]
fn wfst_ar_00117_missing_docs_directory_is_not_found() {
    let app = App::bare("status_no_docs");
    fs::create_dir_all(app.path()).unwrap();
    let outcome = app.run(&["next"]);
    assert_refusal(&outcome, 404, "next");
    assert!(outcome.stderr.contains(&app.docs().display().to_string()));
    let outcome = app.run(&[
        "story",
        "add",
        "--id",
        "Story-1",
        "--increment",
        "Inc-1",
        R,
        "Probe-1",
        "--by",
        "planner",
    ]);
    assert_refusal(&outcome, 404, "story add");
    // WFST-AR-00043: nothing is created.
    assert_eq!(app.tree(), vec!["app"]);
}

#[test]
fn wfst_ar_00117_symbolic_link_is_forbidden() {
    let app = App::new("status_link");
    fixture(&app);
    let outside = app.root.join("outside.md");
    fs::write(&outside, "outside").unwrap();
    fs::remove_file(app.report()).unwrap();
    symlink(&outside, app.report()).unwrap();
    for args in [
        &["next"][..],
        &["story", "defer", "--id", "Story-2", R, "Probe-1"][..],
    ] {
        app.refused(args, 403);
    }
    assert_eq!(fs::read_to_string(&outside).unwrap(), "outside");
}

#[test]
fn wfst_ar_00117_broken_state_file_is_unprocessable() {
    let app = App::new("status_broken");
    fixture(&app);
    let broken = app.state_text().replace("status=draft", "status=final");
    fs::write(app.state(), &broken).unwrap();
    for args in [
        &["next"][..],
        &["report"][..],
        &["story", "defer", "--id", "Story-2", R, "Probe-1"][..],
    ] {
        let outcome = app.refused(args, 422);
        assert!(outcome.stderr.contains("line "), "{}", outcome.stderr);
    }
}

#[test]
fn wfst_ar_00009_unreadable_state_file_is_a_system_error() {
    use std::os::unix::fs::PermissionsExt;
    let app = App::new("status_unreadable");
    fixture(&app);
    fs::set_permissions(app.state(), fs::Permissions::from_mode(0o000)).unwrap();
    if fs::read(app.state()).is_ok() {
        // A process with the capability to bypass file permissions, such as root,
        // can still read the file, so no read failure can be caused here.
        eprintln!("skipped: file permissions do not stop this process");
        fs::set_permissions(app.state(), fs::Permissions::from_mode(0o600)).unwrap();
        return;
    }
    let outcome = app.run(&["story", "defer", "--id", "Story-2", R, "Probe-1"]);
    fs::set_permissions(app.state(), fs::Permissions::from_mode(0o600)).unwrap();
    assert_refusal(&outcome, 500, "story defer");
    assert_eq!(outcome.exit, 5);
}

#[test]
fn wfst_ar_00009_unwritable_docs_directory_is_a_system_error_before_saving() {
    use std::os::unix::fs::PermissionsExt;
    let app = App::new("status_unwritable");
    fixture(&app);
    let before = app.state_text();
    fs::set_permissions(app.docs(), fs::Permissions::from_mode(0o555)).unwrap();
    if fs::write(app.docs().join("probe"), "x").is_ok() {
        eprintln!("skipped: directory permissions do not stop this process");
        fs::set_permissions(app.docs(), fs::Permissions::from_mode(0o755)).unwrap();
        return;
    }
    let outcome = app.run(&["story", "defer", "--id", "Story-2", R, "Probe-1"]);
    fs::set_permissions(app.docs(), fs::Permissions::from_mode(0o755)).unwrap();
    assert_refusal(&outcome, 500, "story defer");
    assert_eq!(app.state_text(), before);
}

// WFST-AR-00068 and WFST-AR-00069.

#[test]
fn wfst_ar_00068_fifo_state_file_or_report_refuses_every_command_without_blocking() {
    for (index, fifo_at_report) in [false, true].into_iter().enumerate() {
        let app = App::new(&format!("fifo_{index}"));
        if fifo_at_report {
            fixture(&app);
            fs::remove_file(app.report()).unwrap();
        }
        let target = if fifo_at_report {
            app.report()
        } else {
            app.state()
        };
        let status = Command::new("mkfifo").arg(&target).status().unwrap();
        assert!(status.success());
        let app_arg = app.path().into_os_string();
        let (sender, receiver) = mpsc::channel();
        thread::spawn(move || {
            let outcomes: Vec<_> = [
                vec!["next"],
                vec![
                    "story",
                    "add",
                    "--id",
                    "Story-9",
                    "--increment",
                    "Inc-1",
                    R,
                    "Probe-1",
                    "--by",
                    "planner",
                ],
            ]
            .into_iter()
            .map(|args| {
                let mut all: Vec<OsString> = args.into_iter().map(OsString::from).collect();
                all.extend(["--app".into(), app_arg.clone()]);
                run(&all, TODAY)
            })
            .collect();
            let _ = sender.send(outcomes);
        });
        let outcomes = receiver
            .recv_timeout(Duration::from_secs(1))
            .expect("the command blocked on a FIFO");
        for outcome in outcomes {
            assert_eq!(outcome.exit, 4, "{}", outcome.stderr);
            assert!(
                outcome.stderr.contains("not a regular file"),
                "{}",
                outcome.stderr
            );
        }
    }
}

#[test]
fn wfst_ar_00069_state_file_not_utf8_names_the_line() {
    let app = App::new("not_utf8");
    fixture(&app);
    let mut bytes = fs::read(app.state()).unwrap();
    let second_line_end = bytes.iter().position(|b| *b == b'\n').unwrap() + 1;
    let third_line = second_line_end
        + bytes[second_line_end..]
            .iter()
            .position(|b| *b == b'\n')
            .unwrap()
        + 1;
    bytes.insert(third_line + 3, 0xFF);
    fs::write(app.state(), &bytes).unwrap();
    for args in [
        &["next"][..],
        &["story", "defer", "--id", "Story-2", R, "Probe-1"][..],
    ] {
        let outcome = app.refused(args, 422);
        assert!(outcome.stderr.contains("line 3"), "{}", outcome.stderr);
    }
}

// WFST-AR-00054 to WFST-AR-00058: syntax.

#[test]
fn wfst_ar_00054_list_items_come_from_repeated_flags() {
    let app = App::new("lists");
    approved_plan(&app);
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
        "--done-when",
        "Criterion-2",
        "--depends",
        "Task-1",
    ]);
    let shown = app.ok(&["task", "show", "--id", "Task-2"]);
    assert!(
        shown.contains("Done when: Criterion-1\nDone when: Criterion-2\n"),
        "{shown}"
    );
    // A comma does not split a value into list items.
    app.refused(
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
            "--done-when",
            "Criterion-1,Criterion-2",
            R,
            "Probe-1",
            "--by",
            "planner",
        ],
        400,
    );
    app.change(&[
        "question",
        "add",
        "--id",
        "Q-1",
        "--item",
        "Task-1",
        "--text",
        "Which?",
        "--option",
        "yes, now",
        "--option",
        "no",
        "--default",
        "yes, now",
    ]);
    let listed = app.ok(&["question", "list"]);
    assert!(
        listed.contains("option: yes, now\toption: no\tdefault: yes, now"),
        "{listed}"
    );
}

#[test]
fn wfst_ar_00054_value_starting_with_dashes_is_a_value() {
    let app = App::new("dash_value");
    approved_plan(&app);
    app.change(&[
        "answer",
        "record",
        "--item",
        "Task-1",
        "--agent",
        "orchestrator",
        "--question",
        "--app",
        "--answer",
        "--request",
    ]);
    let found = app.ok(&["answer", "find", "--item", "Task-1"]);
    assert!(
        found.contains("question: --app\ttext: --request"),
        "{found}"
    );
}

#[test]
fn wfst_ar_00055_unknown_command_subcommand_or_stray_argument_is_refused() {
    let app = App::new("unknown_command");
    fixture(&app);
    for args in [
        &["launch"][..],
        &["story"][..],
        &["story", "fly", "--id", "Story-1", R, "Probe-1"][..],
        &[
            "story",
            "add",
            "Story-3",
            "--increment",
            "Inc-1",
            R,
            "Probe-1",
            "--by",
            "planner",
        ][..],
        &["story", "add", "--id", "Story-3", "Inc-1", R, "Probe-1"][..],
        &[
            "story",
            "add",
            "--id",
            "Story-3",
            "--increment",
            "Inc-1",
            R,
            "Probe-1",
            "--by",
            "planner",
            "extra",
        ][..],
        &["next", "--"][..],
        &[][..],
    ] {
        app.refused(args, 400);
    }
}

#[test]
fn wfst_ar_00056_unknown_flag_is_refused() {
    let app = App::new("unknown_flag");
    approved_plan(&app);
    for args in [
        // Decision 4: the caller cannot give the answer date.
        &[
            "answer",
            "record",
            "--item",
            "plan",
            "--agent",
            "a",
            "--question",
            "Q?",
            "--answer",
            "A.",
            "--date",
            "2026-01-01",
            R,
            "Probe-1",
            "--by",
            "planner",
        ][..],
        &[
            "story",
            "add",
            "--id=Story-3",
            "--increment",
            "Inc-1",
            R,
            "Probe-1",
            "--by",
            "planner",
        ][..],
        &["story", "show", "--id", "Story-1", "--verbose", "yes"][..],
        &["next", "--approves-plan"][..],
        &[
            "story",
            "add",
            "--id",
            "Story-3",
            "--increment",
            "Inc-1",
            "--clear-findings",
            R,
            "Probe-1",
            "--by",
            "planner",
        ][..],
    ] {
        app.refused(args, 400);
    }
}

#[test]
fn wfst_ar_00057_missing_required_flag_is_refused() {
    let app = App::new("missing_flag");
    fixture(&app);
    for args in [
        &["story", "add", "--id", "Story-3", R, "Probe-1"][..],
        &[
            "task",
            "add",
            "--id",
            "Task-3",
            "--story",
            "Story-1",
            "--kind",
            "story",
            "--done-when",
            "Criterion-1",
            R,
            "Probe-1",
            "--by",
            "planner",
        ][..],
        &["task", "state", "--id", "Task-1", R, "Probe-1"][..],
        &["answer", "find"][..],
        &[
            "question",
            "add",
            "--id",
            "Q-2",
            "--item",
            "Task-1",
            "--option",
            "yes",
            "--default",
            "yes",
            R,
            "Probe-1",
            "--by",
            "planner",
        ][..],
        &["req", "status", "--id", "Req-3", R, "Probe-1"][..],
        &["story", "show"][..],
    ] {
        let outcome = app.refused(args, 400);
        assert!(outcome.stderr.contains("required"), "{}", outcome.stderr);
    }
    let outcome = run(&[OsString::from("next")], TODAY);
    assert_refusal(&outcome, 400, "next without --app");
}

#[test]
fn wfst_fr_00086_bring_back_without_increment_is_refused() {
    let app = App::new("bring_back_flag");
    fixture(&app);
    app.change(&["story", "defer", "--id", "Story-2"]);
    let outcome = app.refused(
        &["story", "bring-back", "--id", "Story-2", R, "Probe-1"],
        400,
    );
    assert!(outcome.stderr.contains("--increment"), "{}", outcome.stderr);
}

#[test]
fn wfst_ar_00058_single_value_flag_given_twice_is_refused() {
    let app = App::new("repeated_flag");
    fixture(&app);
    for args in [
        &[
            "story", "defer", "--id", "Story-1", "--id", "Story-2", R, "Probe-1",
        ][..],
        &[
            "story", "defer", "--id", "Story-2", R, "Probe-1", R, "Probe-2",
        ][..],
        &["story", "show", "--id", "Story-1", "--app", "/nonexistent"][..],
        &[
            "answer",
            "record",
            "--item",
            "plan",
            "--agent",
            "a",
            "--question",
            "Q?",
            "--answer",
            "A.",
            "--approves-plan",
            "--approves-plan",
            R,
            "Probe-1",
            "--by",
            "planner",
        ][..],
        &[
            "task",
            "state",
            "--id",
            "Task-1",
            "--to",
            "retired",
            "--clear-findings",
            "--clear-findings",
            R,
            "Probe-1",
            "--by",
            "planner",
        ][..],
    ] {
        app.refused(args, 400);
    }
}

// WFST-AR-00061, WFST-AR-00116, WFST-AR-00093, and WFST-FR-00002:
// command sets and request IDs.

#[test]
fn wfst_ar_00116_wfst_ar_00093_every_command_is_offered() {
    let app = App::new("every_command");
    approved_plan(&app);
    app.change(&[
        "story",
        "add",
        "--id",
        "Story-2",
        "--increment",
        "Inc-1",
        "--depends",
        "Story-1",
    ]);
    app.change(&["story", "defer", "--id", "Story-2"]);
    app.change(&[
        "story",
        "bring-back",
        "--id",
        "Story-2",
        "--increment",
        "Inc-2",
    ]);
    app.change(&["story", "reopen", "--id", "Story-2", "--recheck", "Req-1"]);
    app.change(&["story", "add", "--id", "Story-3", "--increment", "Inc-2"]);
    app.change(&["story", "retire", "--id", "Story-3"]);
    app.change(&["task", "state", "--id", "Task-1", "--to", "in-progress"]);
    app.change(&["task", "state", "--id", "Task-1", "--to", "verified"]);
    app.change(&["task", "state", "--id", "Task-1", "--to", "done"]);
    app.change(&[
        "acceptance",
        "record",
        "--story",
        "Story-1",
        "--result",
        "passed",
        "--test-file",
        "tests/a.rs",
    ]);
    app.change(&[
        "question",
        "add",
        "--id",
        "Q-1",
        "--item",
        "Story-2",
        "--text",
        "Go?",
        "--option",
        "yes",
        "--default",
        "yes",
    ]);
    app.change(&[
        "answer",
        "record",
        "--item",
        "Story-2",
        "--agent",
        "planner",
        "--question",
        "Go?",
        "--answer",
        "Yes.",
        "--question-id",
        "Q-1",
    ]);
    app.change(&["req", "status", "--id", "Req-2", "--status", "draft"]);
    for read in [
        &["next"][..],
        &["revision"][..],
        &["report"][..],
        &["task", "show", "--id", "Task-1"][..],
        &["story", "show", "--id", "Story-2"][..],
        &["answer", "find", "--item", "Story-2"][..],
        &["question", "list"][..],
    ] {
        let state = app.state_text();
        app.ok(read);
        assert_eq!(app.state_text(), state, "{read:?} changed the state");
    }
}

#[test]
fn wfst_ar_00061_request_id_on_read_only_command_is_refused() {
    let app = App::new("read_request");
    fixture(&app);
    for args in [
        &["next", R, "Probe-1"][..],
        &["report", R, "Probe-1"][..],
        &["task", "show", "--id", "Task-1", R, "Probe-1"][..],
        &["story", "show", "--id", "Story-1", R, "Probe-1"][..],
        &["answer", "find", "--item", "plan", R, "Probe-1"][..],
        &["question", "list", R, "Probe-1"][..],
    ] {
        app.refused(args, 400);
    }
}

#[test]
fn wfst_fr_00002_change_without_request_id_is_refused() {
    let app = App::new("no_request");
    fixture(&app);
    for args in [
        &["story", "add", "--id", "Story-3", "--increment", "Inc-1"][..],
        &["story", "defer", "--id", "Story-2"][..],
        &["task", "state", "--id", "Task-1", "--to", "retired"][..],
        &["req", "status", "--id", "Req-3", "--status", "draft"][..],
    ] {
        let outcome = app.refused(args, 400);
        assert!(outcome.stderr.contains("request"), "{}", outcome.stderr);
    }
}

// WFST-AR-00159, WFST-AR-00160, WFST-AR-00062, and WFST-AR-00064: output.

/// Every field of every line is `key: value`, or a bare signal of WFST-FR-00110.
fn assert_key_value_lines(output: &str) {
    assert!(output.ends_with('\n'), "{output:?}");
    for line in output.lines() {
        if matches!(line, "Plan waiting" | "Plan complete") {
            continue;
        }
        for field in line.split('\t') {
            let (key, value) = field
                .split_once(": ")
                .unwrap_or_else(|| panic!("field without 'key: value': {field:?}"));
            assert!(!key.is_empty() && !value.is_empty(), "{field:?}");
        }
    }
}

#[test]
fn wfst_ar_00062_every_output_item_is_a_key_value_line() {
    let app = App::new("key_value");
    assert_key_value_lines(&app.ok(&["next"]));
    approved_plan(&app);
    app.change(&[
        "task",
        "state",
        "--id",
        "Task-1",
        "--to",
        "waiting",
        "--reason",
        "Blocked",
        "--changed-file",
        "src/a.rs",
        "--summary",
        "Adds a",
        "--finding",
        "Finding one",
    ]);
    for args in [
        &["next"][..],
        &["task", "show", "--id", "Task-1"][..],
        &["story", "show", "--id", "Story-1"][..],
        &["answer", "find", "--item", "plan"][..],
        &["answer", "find", "--item", "Task-1"][..],
        &["question", "list"][..],
    ] {
        assert_key_value_lines(&app.ok(args));
    }
    let output = app.change(&["task", "state", "--id", "Task-1", "--to", "planned"]);
    assert_key_value_lines(&output);
}

/// WFST-AR-00160, which replaces WFST-AR-00063: a command without a result line of
/// WFST-AR-00161 writes the gate lines, then the next work answer.
#[test]
fn wfst_ar_00160_change_writes_gate_lines_then_next_work() {
    let app = App::new("gate_lines");
    approved_plan(&app);
    app.change(&["story", "add", "--id", "Story-2", "--increment", "Inc-2"]);
    app.change(&["task", "state", "--id", "Task-1", "--to", "in-progress"]);
    app.change(&["task", "state", "--id", "Task-1", "--to", "verified"]);
    let output = app.change(&["task", "state", "--id", "Task-1", "--to", "done"]);
    assert_eq!(output, "Story acceptance: Story-1\n");
    let output = app.change(&[
        "acceptance",
        "record",
        "--story",
        "Story-1",
        "--result",
        "passed",
    ]);
    assert_eq!(
        output,
        "Story done: Story-1\nIncrement done: Inc-1\nStory acceptance: Story-2\n"
    );
    // A read-only command writes no gate line.
    assert_eq!(app.ok(&["next"]), "Story acceptance: Story-2\n");
}

#[test]
fn wfst_ar_00064_one_line_per_pending_question() {
    let app = App::new("pending_lines");
    fixture(&app);
    app.change(&[
        "question",
        "add",
        "--id",
        "Q-2",
        "--item",
        "Story-1",
        "--text",
        "Split it?",
        "--option",
        "yes",
        "--option",
        "no",
        "--default",
        "no",
    ]);
    let output = app.ok(&["next"]);
    assert_eq!(
        output,
        "Ask product owner: pending questions\n\
         Question: Q-1\titem: Task-1\ttext: Go on?\toption: yes\toption: no\tdefault: yes\n\
         Question: Q-2\titem: Story-1\ttext: Split it?\toption: yes\toption: no\tdefault: no\n"
    );
}

#[test]
fn wfst_ar_00159_plan_approval_and_plan_complete_answers() {
    let app = App::new("signals");
    let question = devtools::next::PLAN_APPROVAL_QUESTION;
    assert_eq!(
        app.ok(&["next"]),
        format!(
            "Ask product owner: plan approval\nQuestion: none\titem: plan\ttext: {question}\t\
             option: approve\toption: reject\tdefault: approve\n"
        )
    );
    approved_plan(&app);
    assert_eq!(app.ok(&["next"]), "Hand off to developer: Task-1\n");
    app.change(&["story", "retire", "--id", "Story-1"]);
    assert_eq!(app.ok(&["next"]), "Plan complete\n");
}
#[test]
fn wfst_ar_00004_refusal_writes_reason_to_standard_error_only() {
    let app = App::new("stderr_only");
    fixture(&app);
    let outcome = app.refused(&["story", "defer", "--id", "Story-9", R, "Probe-1"], 404);
    assert!(outcome.stderr.contains("Story-9"), "{}", outcome.stderr);
}

// WFST-AR-00065: escaped free text on standard output.

const HOSTILE: &str = "First line\nsecond \\n line\\with backslash, key=value";
const HOSTILE_ESCAPED: &str = r"First line\nsecond \\n line\\with backslash, key=value";

#[test]
fn wfst_ar_00065_answer_text_is_escaped_on_one_line() {
    let app = App::new("escape_answer");
    approved_plan(&app);
    app.change(&[
        "answer",
        "record",
        "--item",
        "Task-1",
        "--agent",
        "orchestrator",
        "--question",
        r"Path C:\new?",
        "--answer",
        HOSTILE,
    ]);
    let found = app.ok(&["answer", "find", "--item", "Task-1"]);
    assert_eq!(
        found,
        format!(
            "Answer: {TODAY}\tagent: orchestrator\tquestion: Path C:\\\\new?\ttext: {HOSTILE_ESCAPED}\n"
        )
    );
}

#[test]
fn wfst_ar_00065_wait_reason_files_findings_and_questions_are_escaped() {
    let app = App::new("escape_others");
    approved_plan(&app);
    let output = app.change(&[
        "task",
        "state",
        "--id",
        "Task-1",
        "--to",
        "waiting",
        "--reason",
        r"Wait for C:\new",
        "--changed-file",
        r"src\a.rs",
        "--summary",
        r"Fixes \n handling",
        "--finding",
        r"Leak in \t",
    ]);
    assert!(output.contains(r"waits: Wait for C:\\new"), "{output}");
    let shown = app.ok(&["task", "show", "--id", "Task-1"]);
    assert!(shown.contains(r"Wait reason: Wait for C:\\new"), "{shown}");
    assert!(
        shown.contains("Changed file: src\\\\a.rs\tsummary: Fixes \\\\n handling"),
        "{shown}"
    );
    assert!(
        shown.contains(r"Open review finding: Leak in \\t"),
        "{shown}"
    );
    app.change(&[
        "question",
        "add",
        "--id",
        "Q-1",
        "--item",
        "Task-1",
        "--text",
        r"Use \n?",
        "--option",
        r"a\b",
        "--default",
        r"a\b",
    ]);
    let listed = app.ok(&["question", "list"]);
    assert_eq!(
        listed,
        "Question: Q-1\titem: Task-1\ttext: Use \\\\n?\toption: a\\\\b\tdefault: a\\\\b\n"
    );
}

// WFST-FR-00130 to WFST-FR-00134: read-only commands.

#[test]
fn wfst_fr_00130_report_writes_report_to_standard_output_only() {
    let app = App::new("report_command");
    fixture(&app);
    fs::remove_file(app.report()).unwrap();
    let before = app.tree();
    let output = app.ok(&["report"]);
    assert_eq!(output, report::write(&app.plan()));
    assert_eq!(app.tree(), before);
}

#[test]
fn wfst_ar_00018_read_only_commands_on_missing_state_create_nothing() {
    let app = App::new("read_empty");
    for args in [
        &["next"][..],
        &["report"][..],
        &["question", "list"][..],
        &["answer", "find", "--item", "plan"][..],
    ] {
        app.ok(args);
    }
    app.refused(&["task", "show", "--id", "Task-1"], 404);
    assert_eq!(app.tree(), vec!["app", "app/docs"]);
}

#[test]
fn wfst_fr_00132_task_show_writes_every_task_field() {
    let app = App::new("task_show");
    approved_plan(&app);
    app.change(&[
        "task",
        "add",
        "--id",
        "Task-2",
        "--story",
        "Story-1",
        "--kind",
        "defect",
        "--increment",
        "Inc-1",
        "--done-when",
        "Criterion-1",
        "--done-when",
        "Criterion-2",
        "--depends",
        "Task-1",
        "--covers",
        "Req-1",
    ]);
    app.change(&[
        "task",
        "state",
        "--id",
        "Task-2",
        "--to",
        "waiting",
        "--reason",
        "Blocked by Q-1",
        "--changed-file",
        "src/a.rs",
        "--summary",
        "Adds a",
        "--changed-file",
        "src/b.rs",
        "--summary",
        "Fixes b",
        "--finding",
        "Finding one",
        "--finding",
        "Finding two",
    ]);
    assert_eq!(
        app.ok(&["task", "show", "--id", "Task-2"]),
        "Task: Task-2\nStory: Story-1\nKind: defect\nIncrement: Inc-1\nState: waiting\n\
         Wait reason: Blocked by Q-1\nDepends on: Task-1\nDone when: Criterion-1\nDone when: Criterion-2\n\
         Covers: Req-1\nChanged file: src/a.rs\tsummary: Adds a\n\
         Changed file: src/b.rs\tsummary: Fixes b\nOpen review finding: Finding one\n\
         Open review finding: Finding two\n"
    );
}

#[test]
fn wfst_fr_00133_story_show_writes_every_story_field_and_state() {
    let app = App::new("story_show");
    approved_plan(&app);
    app.change(&[
        "story",
        "add",
        "--id",
        "Story-2",
        "--increment",
        "Inc-1",
        "--depends",
        "Story-1",
    ]);
    app.change(&[
        "task",
        "add",
        "--id",
        "Task-2",
        "--story",
        "Story-2",
        "--kind",
        "story",
        "--increment",
        "Inc-1",
        "--done-when",
        "Criterion-1",
    ]);
    app.change(&["task", "state", "--id", "Task-2", "--to", "retired"]);
    app.change(&[
        "acceptance",
        "record",
        "--story",
        "Story-2",
        "--result",
        "failed",
        "--test-file",
        "tests/b.rs",
    ]);
    app.change(&["story", "reopen", "--id", "Story-2", "--recheck", "Req-1"]);
    let shown = app.ok(&["story", "show", "--id", "Story-2"]);
    assert_eq!(
        shown,
        "Story: Story-2\nState: ready-for-acceptance\nIncrement: Inc-1\nDepends on: Story-1\n\
         Acceptance: pending\nFailed acceptance passes: 1\nRe-check: Req-1\n\
         Acceptance test file: tests/b.rs\nTask: Task-2\tstate: retired\n"
    );
    // Waivers have no command yet; they come from the state file.
    let text = app.state_text().replace(
        "waivers=\ttest-files=tests/b.rs",
        "waivers=Waiver one\ttest-files=tests/b.rs",
    );
    fs::write(app.state(), &text).unwrap();
    let shown = app.ok(&["story", "show", "--id", "Story-2"]);
    assert!(shown.contains("Waiver: Waiver one\n"), "{shown}");
}

#[test]
fn wfst_fr_00134_question_list_writes_one_line_per_question() {
    let app = App::new("question_list");
    assert_eq!(app.ok(&["question", "list"]), "Questions: none\n");
    fixture(&app);
    app.change(&[
        "question",
        "add",
        "--id",
        "Q-2",
        "--item",
        "Story-2",
        "--text",
        "Split?",
        "--option",
        "yes",
        "--option",
        "no",
        "--option",
        "later",
        "--default",
        "later",
    ]);
    assert_eq!(
        app.ok(&["question", "list"]),
        "Question: Q-1\titem: Task-1\ttext: Go on?\toption: yes\toption: no\tdefault: yes\n\
         Question: Q-2\titem: Story-2\ttext: Split?\toption: yes\toption: no\toption: later\tdefault: later\n"
    );
}

#[test]
fn wfst_fr_00131_answer_is_stamped_with_today() {
    let app = App::new("answer_date");
    approved_plan(&app);
    let found = app.ok(&["answer", "find", "--item", "plan"]);
    assert!(found.starts_with(&format!("Answer: {TODAY}\t")), "{found}");
    assert_eq!(app.plan().answers()[0].date.as_str(), TODAY);
}

// WFST-FR-00135 to WFST-FR-00142: task work and questions.

#[test]
fn wfst_fr_00135_changed_files_and_summaries_must_pair() {
    let app = App::new("pair_files");
    approved_plan(&app);
    for args in [
        &[
            "task",
            "state",
            "--id",
            "Task-1",
            "--to",
            "in-progress",
            "--changed-file",
            "src/a.rs",
            R,
            "Probe-1",
            "--by",
            "planner",
        ][..],
        &[
            "task",
            "state",
            "--id",
            "Task-1",
            "--to",
            "in-progress",
            "--summary",
            "Adds a",
            R,
            "Probe-1",
            "--by",
            "planner",
        ][..],
        &[
            "task",
            "state",
            "--id",
            "Task-1",
            "--to",
            "in-progress",
            "--changed-file",
            "src/a.rs",
            "--changed-file",
            "src/b.rs",
            "--summary",
            "Adds a",
            R,
            "Probe-1",
            "--by",
            "planner",
        ][..],
    ] {
        app.refused(args, 400);
    }
}

#[test]
fn wfst_fr_00136_summary_is_set_per_path_and_new_paths_are_added() {
    let app = App::new("set_summaries");
    approved_plan(&app);
    app.change(&[
        "task",
        "state",
        "--id",
        "Task-1",
        "--to",
        "in-progress",
        "--changed-file",
        "src/a.rs",
        "--summary",
        "Adds a",
        "--changed-file",
        "src/b.rs",
        "--summary",
        "Adds b",
    ]);
    app.change(&[
        "task",
        "state",
        "--id",
        "Task-1",
        "--to",
        "verified",
        "--changed-file",
        "src/b.rs",
        "--summary",
        "Fixes b",
        "--changed-file",
        "src/c.rs",
        "--summary",
        "Adds c",
    ]);
    let shown = app.ok(&["task", "show", "--id", "Task-1"]);
    assert!(
        shown.contains(
            "Changed file: src/a.rs\tsummary: Adds a\nChanged file: src/b.rs\tsummary: Fixes b\n\
             Changed file: src/c.rs\tsummary: Adds c\n"
        ),
        "{shown}"
    );
    // Without changed files, the list stays as it is.
    app.change(&["task", "state", "--id", "Task-1", "--to", "done"]);
    assert_eq!(
        app.plan()
            .task(&"Task-1".parse().unwrap())
            .unwrap()
            .changed_files
            .len(),
        3
    );
}

#[test]
fn wfst_fr_00136_refused_transition_records_no_task_work() {
    let app = App::new("refused_work");
    approved_plan(&app);
    app.refused(
        &[
            "task",
            "state",
            "--id",
            "Task-1",
            "--to",
            "done",
            "--changed-file",
            "src/a.rs",
            "--summary",
            "Adds a",
            "--finding",
            "Finding one",
            R,
            "Probe-1",
            "--by",
            "planner",
        ],
        409,
    );
    assert!(!app.state_text().contains("src/a.rs"));
}

#[test]
fn wfst_fr_00137_findings_replace_open_findings() {
    let app = App::new("replace_findings");
    approved_plan(&app);
    app.change(&[
        "task",
        "state",
        "--id",
        "Task-1",
        "--to",
        "in-progress",
        "--finding",
        "Finding one",
        "--finding",
        "Finding two",
    ]);
    app.change(&[
        "task",
        "state",
        "--id",
        "Task-1",
        "--to",
        "verified",
        "--finding",
        "Finding three",
    ]);
    let shown = app.ok(&["task", "show", "--id", "Task-1"]);
    assert!(
        shown.ends_with("Open review finding: Finding three\n"),
        "{shown}"
    );
    assert!(!shown.contains("Finding one"));
    // Without findings, the open findings stay.
    app.change(&["task", "state", "--id", "Task-1", "--to", "in-progress"]);
    assert!(
        app.ok(&["task", "show", "--id", "Task-1"])
            .contains("Finding three")
    );
}

#[test]
fn wfst_fr_00138_same_changed_file_twice_is_refused() {
    let app = App::new("same_file");
    approved_plan(&app);
    app.refused(
        &[
            "task",
            "state",
            "--id",
            "Task-1",
            "--to",
            "in-progress",
            "--changed-file",
            "src/a.rs",
            "--summary",
            "Adds a",
            "--changed-file",
            "src/a.rs",
            "--summary",
            "Adds a again",
            R,
            "Probe-1",
            "--by",
            "planner",
        ],
        400,
    );
}

#[test]
fn wfst_fr_00141_clear_findings_empties_open_findings() {
    let app = App::new("clear_findings");
    approved_plan(&app);
    app.change(&[
        "task",
        "state",
        "--id",
        "Task-1",
        "--to",
        "in-progress",
        "--finding",
        "Finding one",
    ]);
    app.change(&[
        "task",
        "state",
        "--id",
        "Task-1",
        "--to",
        "verified",
        "--clear-findings",
    ]);
    assert!(
        !app.ok(&["task", "show", "--id", "Task-1"])
            .contains("Open review finding")
    );
    assert!(
        app.state_text().contains("\tfindings=\n") || app.state_text().contains("\tfindings=\t")
    );
}

#[test]
fn wfst_fr_00142_findings_with_clear_findings_is_refused() {
    let app = App::new("findings_and_clear");
    approved_plan(&app);
    app.change(&[
        "task",
        "state",
        "--id",
        "Task-1",
        "--to",
        "in-progress",
        "--finding",
        "Finding one",
    ]);
    for args in [
        &[
            "task",
            "state",
            "--id",
            "Task-1",
            "--to",
            "verified",
            "--finding",
            "Finding two",
            "--clear-findings",
            R,
            "Probe-1",
            "--by",
            "planner",
        ][..],
        &[
            "task",
            "state",
            "--id",
            "Task-1",
            "--to",
            "verified",
            "--clear-findings",
            "--finding",
            "Finding two",
            R,
            "Probe-1",
            "--by",
            "planner",
        ][..],
    ] {
        app.refused(args, 400);
    }
    assert!(
        app.ok(&["task", "show", "--id", "Task-1"])
            .contains("Open review finding: Finding one")
    );
}

#[test]
fn wfst_fr_00139_wfst_fr_00140_question_options_and_default() {
    let app = App::new("question_rules");
    fixture(&app);
    app.change(&[
        "question",
        "add",
        "--id",
        "Q-2",
        "--item",
        "Task-1",
        "--text",
        "One option?",
        "--option",
        "only",
        "--default",
        "only",
    ]);
    // The default must equal an option exactly.
    app.refused(
        &[
            "question",
            "add",
            "--id",
            "Q-3",
            "--item",
            "Task-1",
            "--text",
            "T?",
            "--option",
            "Yes",
            "--default",
            "yes",
            R,
            "Probe-1",
            "--by",
            "planner",
        ],
        400,
    );
}

// WFST-AR-00013 and WFST-AR-00014 at the command level.

#[test]
fn wfst_ar_00014_every_change_regenerates_the_report() {
    let app = App::new("report_regenerated");
    for args in [
        &["req", "status", "--id", "Req-1", "--status", "draft"][..],
        &["req", "status", "--id", "Req-1", "--status", "approved"][..],
        &["story", "add", "--id", "Story-1", "--increment", "Inc-1"][..],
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
            "--done-when",
            "Criterion-1",
        ][..],
        &[
            "question",
            "add",
            "--id",
            "Q-1",
            "--item",
            "Task-1",
            "--text",
            "Go?",
            "--option",
            "yes",
            "--default",
            "yes",
        ][..],
        &[
            "answer",
            "record",
            "--item",
            "Task-1",
            "--agent",
            "a",
            "--question",
            "Go?",
            "--answer",
            "Yes.",
            "--question-id",
            "Q-1",
        ][..],
    ] {
        app.change(args);
        app.assert_report_current();
    }
}

#[test]
fn wfst_ar_00013_refused_change_leaves_state_and_report_unchanged() {
    // `App::refused` compares both files before and after each refusal;
    // this test adds a refusal of task work that comes with an allowed transition.
    let app = App::new("refused_unchanged");
    approved_plan(&app);
    app.refused(
        &[
            "task",
            "state",
            "--id",
            "Task-1",
            "--to",
            "in-progress",
            "--changed-file",
            "src/a.rs",
            "--summary",
            "   ",
            R,
            "Probe-1",
            "--by",
            "planner",
        ],
        400,
    );
    assert!(app.state_text().contains("state=planned"));
}

// Security: hostile and malformed arguments.

#[test]
fn wfst_ar_00055_non_utf8_argument_is_refused() {
    let app = App::new("non_utf8");
    fixture(&app);
    let before = app.state_text();
    let outcome = run(
        &[
            OsString::from("story"),
            OsString::from("add"),
            OsString::from("--id"),
            OsString::from_vec(b"Story-\xff".to_vec()),
            OsString::from("--increment"),
            OsString::from("Inc-1"),
            OsString::from("--request"),
            OsString::from("Probe-1"),
            OsString::from("--app"),
            app.path().into_os_string(),
        ],
        TODAY,
    );
    assert_refusal(&outcome, 400, "non-UTF-8");
    assert!(outcome.stderr.contains("UTF-8"), "{}", outcome.stderr);
    assert_eq!(app.state_text(), before);
}

#[test]
fn wfst_ar_00050_hostile_values_are_refused_on_one_escaped_line() {
    let app = App::new("hostile_values");
    fixture(&app);
    let long = "A".repeat(3000);
    for value in [
        "Story-1\n200 OK: fine",
        "Story-1\r",
        "\u{1b}[31mStory-1",
        "Story\u{202e}1",
        "../../etc/passwd",
        "$(touch pwned)",
        "Story-1; rm -rf /",
        long.as_str(),
    ] {
        let outcome = app.refused(
            &[
                "story",
                "add",
                "--id",
                value,
                "--increment",
                "Inc-1",
                R,
                "Probe-1",
                "--by",
                "planner",
            ],
            400,
        );
        assert_eq!(outcome.stderr.lines().count(), 1, "{:?}", outcome.stderr);
        assert!(!outcome.stderr.contains('\u{1b}'));
        assert!(!outcome.stderr.contains('\r'));
        assert!(!outcome.stderr.contains("AAAAA".repeat(20).as_str()));
    }
    for reason in ["Line\rbreak", "Bell\u{7}", "Zero\u{200b}width", "Tab\there"] {
        app.refused(
            &[
                "task", "state", "--id", "Task-1", "--to", "waiting", "--reason", reason, R,
                "Probe-1",
            ],
            400,
        );
    }
    assert!(!app.root.join("pwned").exists());
    assert!(!app.path().join("pwned").exists());
}

#[test]
fn wfst_ar_00065_shell_text_is_stored_verbatim_and_never_run() {
    let app = App::new("shell_text");
    approved_plan(&app);
    let marker = app.root.join("pwned");
    let reason = format!(
        "$(touch {}) `touch {}`; touch {}",
        marker.display(),
        marker.display(),
        marker.display()
    );
    app.change(&[
        "task", "state", "--id", "Task-1", "--to", "waiting", "--reason", &reason,
    ]);
    assert!(!marker.exists());
    assert!(
        app.ok(&["task", "show", "--id", "Task-1"])
            .contains(&reason)
    );
}

/// Regression test for Defect-5:
/// a path from `--app` is escaped in the refusal message,
/// so a line feed in it cannot add a status line, WFST-AR-00050 and WFST-AR-00098.
#[test]
fn wfst_ar_00050_application_path_cannot_add_a_status_line() {
    let app = App::bare("hostile_path");
    let hostile = app.root.join("no\n200 OK: done");
    let outcome = run(
        &[
            OsString::from("next"),
            OsString::from("--app"),
            hostile.into_os_string(),
        ],
        TODAY,
    );
    assert_refusal(&outcome, 404, "hostile --app");
    assert_eq!(outcome.stderr.lines().count(), 1, "{:?}", outcome.stderr);
}

// WFST-AR-00162, WFST-AR-00052, and WFST-AR-00053: exit status 2 after a failed sync.
// `run_with_failed_sync` in `tests/cli_support/mod.rs` makes the directory sync fail.
// Each of these tests fails when the run cannot make the sync fail,
// so a run as uid 0 fails as a whole, WFST-AR-00164, WFST-AR-00171, and DD-017.

/// WFST-AR-00164: the guard of the exit status 2 tests fails the test
/// when the `docs` directory stays readable,
/// as it does for a process that bypasses directory permissions.
/// The test keeps the read permission in place to stand in for that process.
#[test]
#[should_panic(expected = "not proven: ")]
fn wfst_ar_00164_exit_2_test_fails_when_the_sync_cannot_fail() {
    let app = App::new("exit2_unprovable");
    approved_plan(&app);
    assert_sync_can_fail(docs_still_readable(&app));
}

/// WFST-AR-00174: the failure message of WFST-AR-00164 names the cause
/// and offers no test filter, DD-017.
#[test]
fn wfst_ar_00174_exit_2_failure_message_names_the_cause() {
    let failure = std::panic::catch_unwind(|| assert_sync_can_fail(true)).unwrap_err();
    let message = failure
        .downcast_ref::<String>()
        .expect("the failure message is text");
    assert!(
        message.contains("bypasses directory permissions"),
        "{message}"
    );
    assert!(
        message.contains("the directory sync cannot fail"),
        "{message}"
    );
    assert!(message.contains("a user other than uid 0"), "{message}");
    assert!(!message.contains("--skip"), "{message}");
}

/// `story add` of Story-2 with the request ID `request`, by the planner.
fn add_story_2(request: &str) -> [&str; 10] {
    [
        "story",
        "add",
        "--id",
        "Story-2",
        "--increment",
        "Inc-1",
        R,
        request,
        "--by",
        "planner",
    ]
}

#[test]
fn wfst_ar_00162_wfst_ar_00052_wfst_ar_00053_failed_sync_exit_2_with_same_output() {
    let twin = App::new("exit2_twin");
    approved_plan(&twin);
    let expected = twin.ok(&add_story_2("Request-1"));

    let app = App::new("exit2");
    approved_plan(&app);
    let outcome = run_with_failed_sync(&app, &add_story_2("Request-1"));
    assert_eq!(outcome.exit, 2, "{}", outcome.stderr);
    let first = outcome.stderr.lines().next().unwrap();
    assert!(first.starts_with("202 Accepted: "), "{first}");
    assert!(
        first.contains("sync"),
        "the failed write is not named: {first}"
    );
    assert_eq!(outcome.stdout, expected);
    // The state was saved, and a replay of the request repairs the report, WFST-FR-00007.
    assert_eq!(app.plan().stories().len(), 2);
    assert_eq!(
        app.ok(&[
            "story",
            "add",
            "--id",
            "Story-2",
            "--increment",
            "Inc-1",
            R,
            "Request-1"
        ]),
        expected
    );
    app.assert_report_current();
}

/// WFST-STORY-00006-Criterion-5: after an exit with status 2,
/// the next accepted command with a new request ID regenerates the report,
/// even when the report on disk is stale.
#[test]
fn wfst_ar_00162_wfst_ar_00014_next_change_after_exit_2_regenerates_the_report() {
    let app = App::new("exit2_next_change");
    approved_plan(&app);
    let outcome = run_with_failed_sync(&app, &add_story_2("Request-1"));
    // Status 2 differs from done, refused, and system error, so a caller can tell it apart.
    assert_eq!(outcome.exit, 2, "{}", outcome.stderr);
    assert!(
        outcome.stderr.starts_with("202 Accepted: "),
        "{}",
        outcome.stderr
    );
    // The report that the failed command left behind may be stale.
    fs::write(app.report(), "# Stale report\n").unwrap();
    app.ok(&[
        "story",
        "add",
        "--id",
        "Story-3",
        "--increment",
        "Inc-1",
        R,
        "Request-2",
        "--by",
        "planner",
    ]);
    app.assert_report_current();
    let report_text = fs::read_to_string(app.report()).unwrap();
    assert!(report_text.contains("- Story-2: "), "{report_text}");
    assert!(report_text.contains("- Story-3: "), "{report_text}");
}

/// Re-check of WFST-AR-00159 and WFST-AR-00160 for WFST-STORY-00006,
/// with WFST-AR-00053: a change with a result line of WFST-AR-00161
/// that exits with status 2 still writes the result line, then the next work answer,
/// as the same change does with all writes successful.
#[test]
fn wfst_ar_00159_wfst_ar_00160_wfst_ar_00053_exit_2_keeps_the_result_line_first() {
    let record: [&str; 14] = [
        "finding",
        "record",
        "--agent",
        "tester",
        "--item",
        "Task-1",
        "--location",
        "src/a.rs, fn load",
        "--text",
        "Token in the log",
        R,
        "Request-1",
        "--by",
        "orchestrator",
    ];
    let twin = App::new("exit2_result_twin");
    approved_plan(&twin);
    let next = twin.ok(&["next"]);
    let expected = twin.ok(&record);
    assert_eq!(
        expected,
        format!(
            "Finding: Finding-1\tstatus: open\trecorded: new\titem: Task-1\t\
             location: src/a.rs, fn load\tagent: tester\tdate: {TODAY}\t\
             text: Token in the log\n{next}"
        )
    );

    let app = App::new("exit2_result");
    approved_plan(&app);
    let outcome = run_with_failed_sync(&app, &record);
    assert_eq!(outcome.exit, 2, "{}", outcome.stderr);
    assert!(
        outcome.stderr.starts_with("202 Accepted: "),
        "{}",
        outcome.stderr
    );
    assert_eq!(outcome.stdout, expected);
    // WFST-FR-00007: the replay writes the same lines in the same order and repairs the report.
    fs::write(app.report(), "# Stale report\n").unwrap();
    assert_eq!(app.ok(&record), expected);
    app.assert_report_current();
    assert_eq!(app.plan().findings().len(), 1);
}

/// Re-check of WFST-AR-00160 for WFST-STORY-00006, with WFST-AR-00053:
/// a change without a result line that exits with status 2
/// writes the gate lines first, then the next work answer.
#[test]
fn wfst_ar_00160_wfst_ar_00053_exit_2_keeps_gate_lines_before_next_work() {
    let accept: [&str; 10] = [
        "acceptance",
        "record",
        "--story",
        "Story-1",
        "--result",
        "passed",
        R,
        "Request-1",
        "--by",
        "orchestrator",
    ];
    let prepare = |app: &App| {
        approved_plan(app);
        app.change(&["story", "add", "--id", "Story-2", "--increment", "Inc-2"]);
        for to in ["in-progress", "verified", "done"] {
            app.change(&["task", "state", "--id", "Task-1", "--to", to]);
        }
    };
    let twin = App::new("exit2_gates_twin");
    prepare(&twin);
    let expected = twin.ok(&accept);
    assert_eq!(
        expected,
        "Story done: Story-1\nIncrement done: Inc-1\nStory acceptance: Story-2\n"
    );

    let app = App::new("exit2_gates");
    prepare(&app);
    let outcome = run_with_failed_sync(&app, &accept);
    assert_eq!(outcome.exit, 2, "{}", outcome.stderr);
    assert_eq!(outcome.stdout, expected);
    // The gates are raised once: the next change writes no gate line again.
    let after = app.change(&["story", "add", "--id", "Story-3", "--increment", "Inc-2"]);
    assert_eq!(after, "Story acceptance: Story-2\n");
    app.assert_report_current();
}

/// An empty `--app` would name the current directory,
/// so a caller with an unset variable would change an unrelated application.
#[test]
fn wfst_ar_00073_empty_application_directory_is_refused() {
    for args in [
        vec!["next", "--app", ""],
        vec![
            "story",
            "add",
            "--id",
            "Story-1",
            "--increment",
            "MVP",
            "--request",
            "Request-1",
            "--by",
            "planner",
            "--app",
            "",
        ],
    ] {
        let args: Vec<OsString> = args.into_iter().map(OsString::from).collect();
        let outcome = devtools::cli::run(&args, TODAY);
        assert_eq!(outcome.exit, 4, "{outcome:?}");
        assert!(
            outcome.stderr.starts_with("400 Bad Request: flag --app"),
            "{outcome:?}"
        );
        assert!(outcome.stdout.is_empty());
    }
}

/// WFST-STORY-00003-Criterion-4: no command sets a derived story or increment state.
/// WFST-AR-00093 offers no such command, and WFST-AR-00055 refuses every other command,
/// subcommand, and stray argument, so each attempt changes nothing.
#[test]
fn wfst_ar_00055_wfst_ar_00093_derived_story_or_increment_state_cannot_be_set() {
    let app = App::new("derived_state_cannot_be_set");
    approved_plan(&app);
    app.change(&["task", "state", "--id", "Task-1", "--to", "in-progress"]);
    app.change(&["task", "state", "--id", "Task-1", "--to", "verified"]);
    app.change(&["task", "state", "--id", "Task-1", "--to", "done"]);
    for (args, status) in [
        (
            &["story", "state", "--id", "Story-1", "--to", "done"][..],
            400,
        ),
        (&["story", "done", "--id", "Story-1"][..], 400),
        (
            &["story", "reopen", "--id", "Story-1", "--to", "done"][..],
            400,
        ),
        (&["story", "reopen", "--id", "Story-1", "done"][..], 400),
        (
            &["increment", "state", "--id", "Inc-1", "--to", "done"][..],
            400,
        ),
        (&["increment", "done", "--id", "Inc-1"][..], 400),
        (
            &["task", "state", "--id", "Story-1", "--to", "done"][..],
            404,
        ),
        (
            &[
                "acceptance",
                "record",
                "--story",
                "Story-1",
                "--result",
                "done",
            ][..],
            400,
        ),
    ] {
        let mut args = args.to_vec();
        args.extend(["--request", "Probe-1", "--by", "planner"]);
        app.refused(&args, status);
    }
    let shown = app.ok(&["story", "show", "--id", "Story-1"]);
    assert!(shown.contains("State: ready-for-acceptance\n"), "{shown}");
    assert_eq!(
        app.plan().increment_done(&"Inc-1".parse().unwrap()),
        Some(false)
    );
}
