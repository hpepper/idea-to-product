//! Tester confirm tests of the exit status 2 guard of WFST-STORY-00006, for Task-19.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`: WFST-AR-00164, WFST-AR-00171,
//! and WFST-AR-00174, for WFST-STORY-00006-Criterion-5 in `devtools/docs/USER_STORIES.md`.
//! The end-to-end exit status 2 tests of WFST-AR-00162 are in `tests/command_line.rs`
//! and `tests/story_00002_exit_2_tester.rs`.
//! These tests check that the guard holds for a run that can make the sync fail,
//! that every exit status 2 test goes through the guarded helper,
//! and that the test run itself is not uid 0.
//! Each test name starts with the requirement ID it verifies.
//! All data is synthetic.

mod cli_support;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use cli_support::{
    App, SYNC_CANNOT_FAIL, approved_plan, assert_sync_can_fail, docs_still_readable,
};

const MANIFEST_DIR: &str = env!("CARGO_MANIFEST_DIR");

/// The effective user ID of this process, from the kernel process status.
fn effective_uid() -> u32 {
    let status = fs::read_to_string("/proc/self/status").unwrap();
    let line = status
        .lines()
        .find(|line| line.starts_with("Uid:"))
        .expect("Uid line in /proc/self/status");
    line.split_whitespace().nth(2).unwrap().parse().unwrap()
}

/// WFST-AR-00171: the test run uses a user ID other than 0.
#[test]
fn wfst_ar_00171_test_run_is_not_uid_0() {
    assert_ne!(effective_uid(), 0, "{SYNC_CANNOT_FAIL}");
}

/// WFST-AR-00164: for a run that honours directory permissions,
/// the `docs` directory without its read permission is not readable,
/// so the guard lets a valid exit status 2 test pass.
#[test]
fn wfst_ar_00164_guard_passes_when_the_sync_can_fail() {
    let app = App::new("tester_guard_can_fail");
    approved_plan(&app);
    fs::set_permissions(app.docs(), fs::Permissions::from_mode(0o300)).unwrap();
    let readable = docs_still_readable(&app);
    fs::set_permissions(app.docs(), fs::Permissions::from_mode(0o755)).unwrap();
    assert_sync_can_fail(readable);
}

/// WFST-AR-00164 and WFST-AR-00174: the guard fails with the message that names the cause,
/// a process that bypasses directory permissions, and no test filter.
#[test]
fn wfst_ar_00164_wfst_ar_00174_guard_failure_names_the_cause_without_a_filter() {
    let failure = std::panic::catch_unwind(|| assert_sync_can_fail(true)).unwrap_err();
    let message = failure.downcast_ref::<String>().expect("text message");
    assert_eq!(message, SYNC_CANNOT_FAIL);
    assert!(message.contains("uid 0"), "{message}");
    assert!(message.contains("directory sync cannot fail"), "{message}");
    assert!(!message.contains("--skip"), "{message}");
    assert!(!message.contains("exit_2"), "{message}");
}

/// The body of `fn name` in `text`, up to the closing brace at the start of a line.
fn function_body<'a>(text: &'a str, name: &str) -> &'a str {
    let start = text
        .find(&format!("pub fn {name}("))
        .unwrap_or_else(|| panic!("fn {name} not found"));
    let rest = &text[start..];
    let end = rest.find("\n}\n").expect("end of function");
    &rest[..end]
}

/// WFST-AR-00164: the failed-sync helper checks readability while the permission is removed,
/// restores the permission, and only then applies the guard,
/// so a run that cannot make the sync fail fails the test and leaves a removable directory.
#[test]
fn wfst_ar_00164_failed_sync_helper_applies_the_guard_after_restore() {
    let text =
        fs::read_to_string(Path::new(MANIFEST_DIR).join("tests/cli_support/mod.rs")).unwrap();
    let body = function_body(&text, "run_with_failed_sync");
    let removed = body.find("from_mode(0o300)").expect("permission removed");
    let checked = body
        .find("docs_still_readable(app)")
        .expect("readability checked");
    let restored = body.find("from_mode(0o755)").expect("permission restored");
    let guarded = body.find("assert_sync_can_fail(").expect("guard applied");
    assert!(
        removed < checked && checked < restored && restored < guarded,
        "{body}"
    );
}

/// WFST-AR-00164: every test file that expects exit status 2
/// gets the outcome from the guarded helper `run_with_failed_sync`.
#[test]
fn wfst_ar_00164_every_exit_2_test_uses_the_guarded_helper() {
    let mut checked = 0;
    for entry in fs::read_dir(Path::new(MANIFEST_DIR).join("tests")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap();
        if text.contains("outcome.exit, 2") {
            checked += 1;
            assert!(
                text.contains("run_with_failed_sync("),
                "{} expects exit status 2 without the guarded helper",
                path.display()
            );
        }
    }
    assert!(checked >= 2, "exit status 2 tests not found");
}
