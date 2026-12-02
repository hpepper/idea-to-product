//! The real `planstatemachine` binary: exit status, stream separation, and today's date.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`:
//! WFST-AR-00004 to WFST-AR-00006, WFST-AR-00008, WFST-AR-00050, and WFST-FR-00131.
//! Exit status 2, WFST-AR-00007, WFST-AR-00052, and WFST-AR-00053, is tested in process,
//! in `tests/command_line.rs`,
//! where the test can hold the lock during the permission change.
//! Each test name starts with the requirement ID it verifies.
//! All data is synthetic.

mod cli_support;

use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::process::{Command, Output};

use cli_support::App;

fn binary(args: &[OsString]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_planstatemachine"))
        .args(args)
        .output()
        .unwrap()
}

fn with_app(app: &App, args: &[&str]) -> Vec<OsString> {
    let mut all: Vec<OsString> = args.iter().map(OsString::from).collect();
    all.extend(["--app".into(), app.path().into_os_string()]);
    all
}

fn utf8(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).unwrap()
}

#[test]
fn wfst_ar_00006_accepted_command_exits_0_with_standard_output_only() {
    let app = App::new("bin_accepted");
    let output = binary(&with_app(
        &app,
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
    ));
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty(), "{}", utf8(&output.stderr));
    assert!(utf8(&output.stdout).starts_with("Ask product owner: plan approval\n"));

    let read = binary(&with_app(&app, &["story", "show", "--id", "Story-1"]));
    assert_eq!(read.status.code(), Some(0));
    assert!(read.stderr.is_empty());
    assert!(utf8(&read.stdout).starts_with("Story: Story-1\n"));
}

#[test]
fn wfst_ar_00008_wfst_ar_00050_refused_command_exits_4_with_status_line_on_stderr() {
    let app = App::new("bin_refused");
    let output = binary(&with_app(
        &app,
        &[
            "story",
            "defer",
            "--id",
            "Story-9",
            "--request",
            "Request-1",
            "--by",
            "planner",
        ],
    ));
    assert_eq!(output.status.code(), Some(4));
    assert!(output.stdout.is_empty(), "{}", utf8(&output.stdout));
    let stderr = utf8(&output.stderr);
    assert!(stderr.starts_with("404 Not Found: "), "{stderr}");
    assert!(stderr.contains("Story-9"), "{stderr}");
    assert!(!app.state().exists());
}

#[test]
fn wfst_ar_00008_no_arguments_and_non_utf8_argument_exit_4() {
    let output = binary(&[]);
    assert_eq!(output.status.code(), Some(4));
    assert!(utf8(&output.stderr).starts_with("400 Bad Request: usage:"));
    assert!(output.stdout.is_empty());

    let app = App::new("bin_non_utf8");
    let mut args = with_app(&app, &["story", "show", "--id"]);
    args.insert(3, OsString::from_vec(b"Story-\xff\n1".to_vec()));
    let output = binary(&args);
    assert_eq!(output.status.code(), Some(4));
    let stderr = utf8(&output.stderr);
    assert!(stderr.starts_with("400 Bad Request: "), "{stderr}");
    assert_eq!(stderr.lines().count(), 1, "{stderr:?}");
}

#[test]
fn wfst_ar_00050_broken_state_file_exits_4_with_422() {
    let app = App::new("bin_broken");
    std::fs::write(app.state(), "not a state file\n").unwrap();
    let output = binary(&with_app(&app, &["next"]));
    assert_eq!(output.status.code(), Some(4));
    let stderr = utf8(&output.stderr);
    assert!(
        stderr.starts_with("422 Unprocessable Content: "),
        "{stderr}"
    );
    assert!(stderr.contains("line 1"), "{stderr}");
}

/// Today's UTC date from the system, through `date`, which no Rust standard API offers.
fn system_date_utc() -> String {
    let output = Command::new("date").args(["-u", "+%F"]).output().unwrap();
    utf8(&output.stdout).trim().to_owned()
}

#[test]
fn wfst_fr_00131_binary_stamps_answers_with_utc_date() {
    let app = App::new("bin_date");
    let before = system_date_utc();
    let output = binary(&with_app(
        &app,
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
            "--request",
            "Request-1",
            "--by",
            "planner",
        ],
    ));
    let after = system_date_utc();
    assert_eq!(output.status.code(), Some(0), "{}", utf8(&output.stderr));
    let date = app.plan().answers()[0].date.as_str().to_owned();
    // The check spans a possible change of day during the test.
    assert!(
        date == before || date == after,
        "{date} not {before} or {after}"
    );
    assert_eq!(date.len(), 10);
    // Under another time zone, the date stays UTC.
    let app = App::new("bin_date_zone");
    let output = Command::new(env!("CARGO_BIN_EXE_planstatemachine"))
        .args(with_app(
            &app,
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
                "--request",
                "Request-1",
                "--by",
                "planner",
            ],
        ))
        .env("TZ", "Pacific/Kiritimati")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    let date = app.plan().answers()[0].date.as_str().to_owned();
    assert!(date == before || date == system_date_utc(), "{date}");
}
