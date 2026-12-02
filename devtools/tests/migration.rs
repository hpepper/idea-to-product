//! Migration with `import`, the file size limit, and the calendar date check.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`:
//! WFST-FR-00061, WFST-FR-00180 to WFST-FR-00190, and WFST-AR-00089 to WFST-AR-00096.
//! Each test name starts with the requirement ID it verifies.
//! Tests marked `ignore` prove an open defect; run them with `cargo test -- --ignored`.
//! All data is synthetic.

mod cli_support;

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use cli_support::{App, TODAY, assert_refusal};
use devtools::cli::Outcome;
use devtools::files::MAX_FILE_BYTES;
use devtools::{report, store};

const R: &str = "--request";

fn rec(fields: &[&str]) -> String {
    fields.join("\t")
}

/// An import file with every record type,
/// fields in a free order, and empty fields left out.
fn import_lines() -> Vec<String> {
    vec![
        "planstatemachine-state 1".to_owned(),
        rec(&["increment", "id=Inc-1"]),
        rec(&["requirement", "status=approved", "id=Req-1"]),
        rec(&[
            "story",
            "id=Story-1",
            "increment=Inc-1",
            "placement=active",
            "acceptance=pending",
            "failed=0",
        ]),
        rec(&[
            "story",
            "failed=0",
            "acceptance=pending",
            "placement=active",
            "increment=Inc-1",
            "id=Story-2",
        ]),
        rec(&[
            "task",
            "id=Task-1",
            "story=Story-1",
            "kind=story",
            "increment=Inc-1",
            "done-when=Criterion-1",
            "covers=Req-1",
            "state=done",
        ]),
        rec(&[
            "task",
            "state=waiting",
            "wait=Waits for the vendor",
            "id=Task-2",
            "story=Story-1",
            "kind=story",
            "increment=Inc-1",
            "depends=Task-1",
        ]),
        rec(&[
            "task",
            "id=Task-3",
            "story=Story-2",
            "kind=defect",
            "increment=Inc-1",
            "state=planned",
        ]),
        rec(&[
            "question",
            "id=Q-1",
            "item=Task-3",
            "text=Split it?",
            "options=yes,no",
            "default=yes",
        ]),
        rec(&[
            "answer",
            "date=2025-03-04",
            "agent=orchestrator",
            "item=plan",
            "approves=yes",
            "question=Approve the plan?",
            "text=Yes.",
        ]),
        rec(&[
            "finding",
            "id=Finding-1",
            "date=2025-03-05",
            "agent=tester",
            "item=Task-1",
            "location=src/a.rs",
            "text=Token in the log",
            "status=open",
        ]),
    ]
}

fn joined(lines: &[String]) -> String {
    lines.iter().map(|line| format!("{line}\n")).collect()
}

fn import_text() -> String {
    joined(&import_lines())
}

/// The import file path, inside the test directory but outside the application.
fn import_path(app: &App) -> PathBuf {
    app.root.join("import.txt")
}

fn write_import(app: &App, text: &str) -> PathBuf {
    let path = import_path(app);
    fs::write(&path, text).unwrap();
    path
}

fn import(app: &App, path: &Path, request: &str) -> Outcome {
    app.run(&["import", "--file", &path.display().to_string(), R, request])
}

fn import_ok(app: &App, text: &str) -> String {
    let path = write_import(app, text);
    let outcome = import(app, &path, "Import-1");
    assert_eq!(outcome.exit, 0, "{}", outcome.stderr);
    assert!(outcome.stderr.is_empty());
    outcome.stdout
}

/// Imports a broken file and checks the refusal: 422, the import file line, and no file
/// created in the application.
fn assert_import_refused(text: &str, line: usize, needle: &str) {
    let app = App::new(&format!("refused_{}", unique_name(text)));
    let path = write_import(&app, text);
    let outcome = import(&app, &path, "Import-1");
    assert_refusal(&outcome, 422, needle);
    let first = outcome.stderr.lines().next().unwrap();
    assert!(
        first.starts_with(&format!(
            "422 Unprocessable Content: import file line {line}: "
        )),
        "{needle}: {first}"
    );
    assert!(first.contains(needle), "{needle}: {first}");
    assert_eq!(
        app.tree(),
        vec!["app", "app/docs", "import.txt"],
        "{needle}"
    );
}

/// A short, stable directory name for a test text.
fn unique_name(text: &str) -> String {
    let mut hash: u64 = 1469598103934665603;
    for byte in text.bytes() {
        hash = (hash ^ u64::from(byte)).wrapping_mul(1099511628211);
    }
    format!("{hash:016x}")
}

fn with_line(line: usize, new: &str) -> String {
    let mut lines = import_lines();
    lines[line - 1] = new.to_owned();
    joined(&lines)
}

fn with_field(line: usize, key: &str, value: &str) -> String {
    let mut lines = import_lines();
    let prefix = format!("{key}=");
    let mut found = false;
    let parts: Vec<String> = lines[line - 1]
        .split('\t')
        .map(|part| {
            if part.starts_with(&prefix) {
                found = true;
                format!("{key}={value}")
            } else {
                part.to_owned()
            }
        })
        .collect();
    lines[line - 1] = parts.join("\t");
    if !found {
        lines[line - 1].push_str(&format!("\t{key}={value}"));
    }
    joined(&lines)
}

// WFST-FR-00180, WFST-FR-00181, WFST-FR-00187 to WFST-FR-00189: a good import.

#[test]
fn wfst_fr_00180_import_creates_the_state_of_an_empty_plan() {
    let app = App::new("import_creates");
    import_ok(&app, &import_text());
    let plan = app.plan();
    let expected = store::read_import(&import_text()).unwrap();
    assert_eq!(plan.stories(), expected.stories());
    assert_eq!(plan.tasks(), expected.tasks());
    assert_eq!(plan.requirements(), expected.requirements());
    assert_eq!(plan.questions(), expected.questions());
    assert_eq!(plan.answers(), expected.answers());
    assert_eq!(plan.findings(), expected.findings());
    assert!(plan.is_approved());
    let task = plan.task(&"Task-2".parse().unwrap()).unwrap();
    assert_eq!(
        task.wait_reason.as_ref().unwrap().as_str(),
        "Waits for the vendor"
    );
    app.assert_report_current();
    // The state file is in the exact form, so every later command reads it.
    assert!(
        app.ok(&["next"])
            .starts_with("Ask product owner: pending questions\n")
    );
}

#[test]
fn wfst_fr_00181_fields_in_any_order_and_empty_fields_left_out() {
    // The same plan in the exact form of the state file.
    let canonical = store::write(&store::read_import(&import_text()).unwrap());
    let full = store::read(&canonical).unwrap();
    let lenient = store::read_import(&import_text()).unwrap();
    assert_eq!(lenient, full);
    // The exact form is an import file too.
    assert_eq!(store::read_import(&canonical).unwrap(), full);
    // A field left out and a field given empty mean the same.
    let empty_given = with_field(4, "depends", "");
    assert_eq!(store::read_import(&empty_given).unwrap(), full);
}

#[test]
fn wfst_fr_00181_left_out_field_that_needs_a_value_is_refused() {
    let mut lines = import_lines();
    lines[3] = rec(&[
        "story",
        "id=Story-1",
        "increment=Inc-1",
        "acceptance=pending",
        "failed=0",
    ]);
    assert_import_refused(&joined(&lines), 4, "placement");
}

#[test]
fn wfst_fr_00187_request_log_holds_only_the_import_request() {
    let app = App::new("import_request_log");
    import_ok(&app, &import_text());
    let state = app.state_text();
    let requests: Vec<&str> = state
        .lines()
        .filter(|line| line.starts_with("request\t"))
        .collect();
    assert_eq!(requests.len(), 1, "{requests:?}");
    assert!(
        requests[0].starts_with("request\tid=Import-1\tcommand=import,--file,"),
        "{}",
        requests[0]
    );
}

#[test]
fn wfst_fr_00188_imported_dates_are_kept() {
    let app = App::new("import_dates");
    import_ok(&app, &import_text());
    let plan = app.plan();
    assert_eq!(plan.answers()[0].date.as_str(), "2025-03-04");
    assert_eq!(plan.findings()[0].date.as_str(), "2025-03-05");
    assert_ne!(TODAY, "2025-03-04");
}

#[test]
fn wfst_fr_00189_imported_counts_come_before_next_work() {
    let app = App::new("import_counts");
    let output = import_ok(&app, &import_text());
    let next = app.ok(&["next"]);
    assert_eq!(
        output,
        format!(
            "Imported: 2 stories, 3 tasks, 1 requirements, 1 answers, 1 questions, 1 findings\n{next}"
        )
    );
}

#[test]
fn wfst_fr_00189_header_only_import_imports_nothing() {
    let app = App::new("import_header_only");
    let output = import_ok(&app, "planstatemachine-state 1\n");
    assert!(
        output.starts_with(
            "Imported: 0 stories, 0 tasks, 0 requirements, 0 answers, 0 questions, 0 findings\n"
        ),
        "{output}"
    );
}

/// An import brings in a done story and a done increment without finishing them,
/// so it writes no gate line; the next change writes none for them either.
#[test]
fn wfst_fr_00193_import_of_done_story_writes_no_gate_line() {
    let app = App::new("import_gates");
    let mut lines = import_lines();
    lines.truncate(6);
    lines[3] = rec(&[
        "story",
        "id=Story-1",
        "increment=Inc-1",
        "placement=active",
        "acceptance=passed",
        "failed=0",
    ]);
    lines[4] = rec(&[
        "story",
        "id=Story-2",
        "increment=Inc-2",
        "placement=active",
        "acceptance=pending",
        "failed=0",
    ]);
    lines.insert(2, rec(&["increment", "id=Inc-2"]));
    let output = import_ok(&app, &joined(&lines));
    assert!(
        output.starts_with("Imported: 2 stories, 1 tasks, "),
        "{output}"
    );
    assert!(!output.contains("Story done"), "{output}");
    assert!(!output.contains("Increment done"), "{output}");
    let shown = app.ok(&["story", "show", "--id", "Story-1"]);
    assert!(shown.contains("State: done\n"), "{shown}");
    // WFST-FR-00191 and WFST-FR-00192: a later change compares with the imported state.
    let output = app.change(&["story", "add", "--id", "Story-3", "--increment", "Inc-2"]);
    assert!(!output.contains("done:"), "{output}");
}

// WFST-FR-00182 to WFST-FR-00184, WFST-FR-00186, and WFST-FR-00061: broken import files.

#[test]
fn wfst_fr_00182_import_without_version_line_is_refused() {
    let mut lines = import_lines();
    lines.remove(0);
    assert_import_refused(&joined(&lines), 1, "planstatemachine-state 1");
    assert_import_refused(&with_line(1, "planstatemachine-state 2"), 1, "first line");
    assert_import_refused("", 1, "first line");
}

#[test]
fn wfst_fr_00183_format_rules_of_the_state_file_apply() {
    // WFST-AR-00019.
    assert_import_refused(
        &with_line(2, "milestone\tid=Inc-1"),
        2,
        "unknown record type",
    );
    assert_import_refused(&with_field(2, "color", "red"), 2, "unknown field");
    assert_import_refused(&with_line(2, "increment\tid"), 2, "'='");
    assert_import_refused(&with_line(2, "increment\tid=Inc-1\tid=Inc-1"), 2, "twice");
    assert_import_refused(&with_field(9, "text", r"Split \x it?"), 9, "escape");
    assert_import_refused(import_text().strip_suffix('\n').unwrap(), 11, "line feed");
    let mut lines = import_lines();
    lines.swap(1, 2);
    assert_import_refused(&joined(&lines), 3, "increment");
    assert_import_refused(
        &with_field(6, "changed-files", "src/a.rs"),
        6,
        "changed-summaries",
    );
}

#[test]
fn wfst_fr_00183_value_rules_apply() {
    // WFST-AR-00021.
    assert_import_refused(&with_field(4, "id", "-bad"), 4, "id");
    assert_import_refused(&with_field(7, "wait", "   "), 7, "wait");
    assert_import_refused(&with_field(9, "text", r"Line\nfeed"), 9, "text");
    assert_import_refused(&with_field(4, "placement", "paused"), 4, "placement");
}

#[test]
fn wfst_fr_00183_consistency_rules_apply() {
    // WFST-AR-00022.
    assert_import_refused(&with_field(8, "story", "Story-9"), 8, "Story-9");
    assert_import_refused(&with_field(7, "wait", ""), 7, "wait");
    assert_import_refused(&with_field(3, "status", "superseded"), 3, "replaced-by");
    // WFST-AR-00041.
    assert_import_refused(&with_field(5, "increment", "Inc-9"), 5, "Inc-9");
    assert_import_refused(&with_field(4, "id", "plan"), 4, "plan");
    assert_import_refused(
        &with_field(6, "done-when", "Criterion-1,Criterion-1"),
        6,
        "twice",
    );
    assert_import_refused(&with_field(10, "item", "Task-1"), 10, "plan");
    // WFST-AR-00048: a dependency cycle.
    assert_import_refused(&with_field(6, "depends", "Task-2"), 6, "cycle");
}

#[test]
fn wfst_fr_00183_finding_and_date_rules_apply() {
    // WFST-AR-00088.
    assert_import_refused(&with_field(11, "id", "Finding-2"), 11, "Finding-2");
    assert_import_refused(&with_field(11, "status", "closed"), 11, "reason");
    assert_import_refused(&with_field(11, "item", "Req-1"), 11, "Req-1");
    // WFST-AR-00096.
    assert_import_refused(&with_field(10, "date", "2025-02-29"), 10, "date");
    assert_import_refused(&with_field(11, "date", "2025-3-05"), 11, "date");
}

#[test]
fn wfst_fr_00183_exact_form_is_not_required() {
    // WFST-AR-00044 is not one of the rules of WFST-FR-00183.
    let plan = store::read_import(&with_field(4, "failed", "+2")).unwrap();
    assert_eq!(plan.stories()[0].failed_acceptance_passes, 2);
}

#[test]
fn wfst_fr_00183_import_not_utf8_names_the_line() {
    let app = App::new("import_not_utf8");
    let mut bytes = import_text().into_bytes();
    let third = bytes
        .iter()
        .enumerate()
        .filter(|(_, byte)| **byte == b'\n')
        .nth(1)
        .unwrap()
        .0
        + 1;
    bytes.insert(third + 2, 0xFF);
    let path = import_path(&app);
    fs::write(&path, &bytes).unwrap();
    let outcome = import(&app, &path, "Import-1");
    assert_refusal(&outcome, 422, "not UTF-8");
    assert!(
        outcome.stderr.contains("import file line 3: "),
        "{}",
        outcome.stderr
    );
    assert!(outcome.stderr.contains("UTF-8"), "{}", outcome.stderr);
}

#[test]
fn wfst_fr_00184_refusal_names_import_file_line_and_problem() {
    assert_import_refused(&with_field(7, "depends", "Task-9"), 7, "Task-9");
}

#[test]
fn wfst_fr_00061_dependency_on_an_id_not_in_the_input_is_refused() {
    assert_import_refused(&with_field(7, "depends", "Task-9"), 7, "Task-9");
    assert_import_refused(&with_field(5, "depends", "Story-9"), 5, "Story-9");
}

#[test]
fn wfst_fr_00186_request_record_in_import_is_refused() {
    let mut lines = import_lines();
    lines.push(rec(&[
        "request",
        "id=Request-1",
        "command=next",
        "output=Plan complete\\n",
    ]));
    assert_import_refused(&joined(&lines), 12, "request");
}

// WFST-FR-00185: only an empty plan takes an import.

#[test]
fn wfst_fr_00185_import_into_a_plan_with_records_is_a_conflict() {
    let app = App::new("import_not_empty");
    app.change(&["story", "add", "--id", "Story-9", "--increment", "Inc-9"]);
    let path = write_import(&app, &import_text());
    let state = app.state_text();
    let outcome = import(&app, &path, "Import-1");
    assert_refusal(&outcome, 409, "not empty");
    assert_eq!(app.state_text(), state);
}

#[test]
fn wfst_fr_00185_header_only_state_file_takes_an_import() {
    let app = App::new("import_header_state");
    fs::write(app.state(), "planstatemachine-state 1\n").unwrap();
    import_ok(&app, &import_text());
    assert_eq!(app.plan().tasks().len(), 3);
}

// WFST-AR-00093: `import` is a changing command with a request ID.

#[test]
fn wfst_ar_00093_import_needs_a_request_and_replays() {
    let app = App::new("import_replay");
    let path = write_import(&app, &import_text());
    let file = path.display().to_string();
    app.refused(&["import", "--file", &file], 400);
    let first = import(&app, &path, "Import-1");
    assert_eq!(first.exit, 0, "{}", first.stderr);
    let state = app.state_text();
    // A repeat with the same request ID replays, even after the file changed.
    fs::write(&path, "planstatemachine-state 1\n").unwrap();
    let again = import(&app, &path, "Import-1");
    assert_eq!(again, first);
    assert_eq!(app.state_text(), state);
    // A new request ID is a second import into a plan that is no longer empty.
    assert_refusal(&import(&app, &path, "Import-2"), 409, "second import");
    // The flag takes no empty path and the command no other flag.
    app.refused(&["import", "--file", "", R, "Import-3"], 409);
    let fresh = App::new("import_flags");
    for args in [
        &["import", "--file", "", R, "Import-1"][..],
        &["import", R, "Import-1"][..],
        &[
            "import", "--file", "a.txt", "--file", "b.txt", R, "Import-1",
        ][..],
        &["import", "--file", "a.txt", "--force", R, "Import-1"][..],
    ] {
        fresh.refused(args, 400);
    }
}

// WFST-AR-00089 to WFST-AR-00092: files.

#[test]
fn wfst_ar_00089_wfst_ar_00091_import_writes_only_in_the_application() {
    use std::os::unix::fs::MetadataExt;
    let app = App::new("import_writes");
    let path = write_import(&app, &import_text());
    let before = fs::metadata(&path).unwrap();
    let outcome = import(&app, &path, "Import-1");
    assert_eq!(outcome.exit, 0, "{}", outcome.stderr);
    assert_eq!(
        app.tree(),
        vec![
            "app".to_owned(),
            "app/docs".to_owned(),
            "app/docs/PLAN_STATE.txt".to_owned(),
            "app/docs/PLAN_STATUS.md".to_owned(),
            "import.txt".to_owned(),
        ]
    );
    let after = fs::metadata(&path).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), import_text());
    assert_eq!(after.mtime(), before.mtime());
    assert_eq!(after.mtime_nsec(), before.mtime_nsec());
    assert_eq!(after.ino(), before.ino());
}

#[test]
fn wfst_ar_00091_refused_import_leaves_the_file_unchanged() {
    let app = App::new("import_refused_unchanged");
    let text = with_field(7, "depends", "Task-9");
    let path = write_import(&app, &text);
    assert_eq!(import(&app, &path, "Import-1").exit, 4);
    assert_eq!(fs::read_to_string(&path).unwrap(), text);
}

#[test]
fn wfst_ar_00090_import_file_may_sit_anywhere_and_relative_paths_work() {
    let app = App::new("import_anywhere");
    let elsewhere = app.root.join("deep").join("dir");
    fs::create_dir_all(&elsewhere).unwrap();
    let path = elsewhere.join("plan import.txt");
    fs::write(&path, import_text()).unwrap();
    let outcome = import(&app, &path, "Import-1");
    assert_eq!(outcome.exit, 0, "{}", outcome.stderr);
}

#[test]
fn wfst_ar_00092_linked_or_irregular_import_file_is_forbidden() {
    let app = App::new("import_link");
    let real = write_import(&app, &import_text());
    let link = app.root.join("link.txt");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    assert_refusal(&import(&app, &link, "Import-1"), 403, "link");
    let directory = app.root.join("a_directory");
    fs::create_dir(&directory).unwrap();
    assert_refusal(&import(&app, &directory, "Import-1"), 403, "directory");
    assert!(!app.state().exists());
}

#[test]
fn wfst_ar_00092_fifo_import_file_is_refused_without_blocking() {
    let app = App::new("import_fifo");
    let fifo = app.root.join("fifo");
    assert!(
        Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .unwrap()
            .success()
    );
    let (sender, receiver) = mpsc::channel();
    let app_path = app.path();
    let fifo_arg = fifo.clone();
    thread::spawn(move || {
        let args: Vec<std::ffi::OsString> = vec![
            "import".into(),
            "--file".into(),
            fifo_arg.into_os_string(),
            R.into(),
            "Import-1".into(),
            "--by".into(),
            "planner".into(),
            "--app".into(),
            app_path.into_os_string(),
        ];
        let _ = sender.send(devtools::cli::run(&args, TODAY));
    });
    let outcome = receiver
        .recv_timeout(Duration::from_secs(1))
        .expect("import blocked on a FIFO");
    assert_refusal(&outcome, 403, "FIFO");
}

#[test]
fn wfst_ar_00092_missing_import_file_is_not_found() {
    let app = App::new("import_missing");
    let missing = app.root.join("missing.txt");
    let outcome = import(&app, &missing, "Import-1");
    assert_refusal(&outcome, 404, "missing");
    assert_eq!(app.tree(), vec!["app", "app/docs"]);
}

// WFST-AR-00094: full paths in refusal messages.

#[test]
fn wfst_ar_00094_refusal_shows_the_full_import_file_path() {
    let app = App::new("import_full_path");
    let long_dir = app
        .root
        .join("a-very-long-directory-name-to-pass-the-64-character-cut".repeat(2));
    fs::create_dir_all(&long_dir).unwrap();
    let missing = long_dir.join("missing-import.txt");
    let outcome = import(&app, &missing, "Import-1");
    assert!(
        outcome.stderr.contains(&missing.display().to_string()),
        "{}",
        outcome.stderr
    );
    let link = long_dir.join("link.txt");
    std::os::unix::fs::symlink(write_import(&app, &import_text()), &link).unwrap();
    let outcome = import(&app, &link, "Import-1");
    assert!(
        outcome.stderr.contains(&link.display().to_string()),
        "{}",
        outcome.stderr
    );
}

/// Regression test for Defect-13:
/// a refusal message shows a path with quotes and apostrophes as it is, WFST-AR-00094.
#[test]
fn wfst_ar_00094_path_with_quotes_is_shown_as_it_is() {
    let app = App::new("import_quoted_path");
    let missing = app.root.join("it's \"quoted\".txt");
    let outcome = import(&app, &missing, "Import-1");
    assert!(
        outcome.stderr.contains(&missing.display().to_string()),
        "{}",
        outcome.stderr
    );
}

/// Regression test for Defect-12:
/// an import file path with a character of Cc, Cf, Zl, or Zp is refused with 400,
/// before anything is saved.
#[test]
fn wfst_fr_00194_import_path_with_hidden_character_is_refused() {
    for (index, name) in [
        "bad\u{1b}name.txt",
        "bell\u{7}.txt",
        "tab\there.txt",
        "line\nfeed.txt",
        "delete\u{7f}.txt",
        "next\u{85}line.txt",
        "zero\u{200b}width.txt",
        "right\u{202e}to-left.txt",
        "line\u{2028}separator.txt",
        "paragraph\u{2029}separator.txt",
    ]
    .iter()
    .enumerate()
    {
        let app = App::new(&format!("import_hostile_path_{index}"));
        let path = app.root.join(name);
        fs::write(&path, import_text()).unwrap();
        let outcome = import(&app, &path, "Import-1");
        assert_refusal(&outcome, 400, name);
        assert_eq!(
            outcome.stderr.lines().count(),
            1,
            "{name:?}: {:?}",
            outcome.stderr
        );
        assert!(!app.state().exists(), "{name:?}");
        assert_eq!(fs::read_to_string(&path).unwrap(), import_text());
    }
}

#[test]
fn wfst_fr_00194_import_path_with_visible_unicode_is_accepted() {
    let app = App::new("import_unicode_path");
    let path = app.root.join("plän \"import\" it's.txt");
    fs::write(&path, import_text()).unwrap();
    let outcome = import(&app, &path, "Import-1");
    assert_eq!(outcome.exit, 0, "{}", outcome.stderr);
    // The logged command keeps the path, and the state file stays readable.
    assert_eq!(app.run(&["next"]).exit, 0);
}

/// The only free value that reaches the request log unchecked by the value rules is the
/// import file path, so the test drives WFST-AR-00097 through it: after every command,
/// accepted or refused, the state file is still readable.
#[test]
fn wfst_ar_00097_no_command_saves_an_unreadable_request_log() {
    for (index, name) in ["esc\u{1b}.txt", "zero\u{200b}width.txt", "line\u{2028}.txt"]
        .iter()
        .enumerate()
    {
        let app = App::new(&format!("request_log_rule_{index}"));
        let path = app.root.join(name);
        fs::write(&path, import_text()).unwrap();
        let outcome = import(&app, &path, "Import-1");
        assert_refusal(&outcome, 400, name);
        assert!(!app.state().exists(), "{name:?}");
        assert_eq!(app.run(&["next"]).exit, 0, "{name:?}");
    }
    // An answer text with line feeds is allowed in the request log and stays readable.
    let app = App::new("request_log_line_feed");
    app.change(&[
        "answer",
        "record",
        "--item",
        "plan",
        "--agent",
        "orchestrator",
        "--question",
        "Q?",
        "--answer",
        "First line\nsecond line",
    ]);
    assert_eq!(app.run(&["next"]).exit, 0);
}

// WFST-FR-00190 and WFST-AR-00095: the size limit.

/// A sparse file of the given length, which takes no disk space and no write time.
fn sparse(path: &Path, length: u64) {
    File::create(path).unwrap().set_len(length).unwrap();
}

#[test]
fn wfst_fr_00190_import_file_over_the_limit_is_refused() {
    assert_eq!(MAX_FILE_BYTES, 10_485_760);
    let app = App::new("import_too_large");
    let path = import_path(&app);
    sparse(&path, MAX_FILE_BYTES + 1);
    let outcome = import(&app, &path, "Import-1");
    assert_refusal(&outcome, 422, "too large");
    assert!(
        outcome.stderr.contains(&path.display().to_string()),
        "{}",
        outcome.stderr
    );
    assert!(outcome.stderr.contains("10485760"), "{}", outcome.stderr);
    assert!(!app.state().exists());
}

#[test]
fn wfst_fr_00190_import_file_at_the_limit_is_read() {
    let app = App::new("import_at_limit");
    let path = import_path(&app);
    // A valid header, then padding up to the limit, which the format refuses later.
    let mut text = import_text();
    text.push_str("increment\tid=");
    let padding = usize::try_from(MAX_FILE_BYTES).unwrap() - text.len() - 1;
    text.push_str(&"a".repeat(padding));
    text.push('\n');
    assert_eq!(text.len() as u64, MAX_FILE_BYTES);
    fs::write(&path, &text).unwrap();
    let outcome = import(&app, &path, "Import-1");
    assert_refusal(&outcome, 422, "at limit");
    assert!(
        outcome.stderr.contains("import file line 12"),
        "{}",
        outcome.stderr
    );
    assert!(
        !outcome.stderr.contains("larger than"),
        "{}",
        outcome.stderr
    );
}

#[test]
fn wfst_ar_00095_state_file_over_the_limit_refuses_every_command() {
    let app = App::new("state_too_large");
    sparse(&app.state(), MAX_FILE_BYTES + 1);
    for args in [
        &["next"][..],
        &["report"][..],
        &[
            "story",
            "add",
            "--id",
            "Story-1",
            "--increment",
            "Inc-1",
            R,
            "Request-1",
            "--by",
            "planner",
        ][..],
    ] {
        let outcome = app.refused(args, 422);
        assert!(
            outcome.stderr.contains(&app.state().display().to_string()),
            "{}",
            outcome.stderr
        );
        assert!(outcome.stderr.contains("10485760"), "{}", outcome.stderr);
    }
    assert_eq!(fs::metadata(app.state()).unwrap().len(), MAX_FILE_BYTES + 1);
}

// WFST-AR-00096: calendar dates.

/// A one-answer file whose answer date is `date`, in the exact form of the state file.
fn file_with_answer_date(date: &str) -> String {
    format!(
        "planstatemachine-state 1\nanswer\tdate={date}\tagent=orchestrator\titem=plan\t\
         question-id=\tapproves=no\tquestion=Q?\ttext=A.\n"
    )
}

const VALID_DATES: [&str; 9] = [
    "2024-02-29",
    "2000-02-29",
    "1600-02-29",
    "2023-02-28",
    "2026-01-31",
    "2026-04-30",
    "2026-12-31",
    "1999-12-31",
    "2026-11-30",
];

const INVALID_DATES: [&str; 18] = [
    "2023-02-29",
    "1900-02-29",
    "2100-02-29",
    "2026-02-30",
    "2026-04-31",
    "2026-06-31",
    "2026-13-01",
    "2026-00-10",
    "2026-01-00",
    "2026-01-32",
    "2026-1-01",
    "26-01-01",
    "2026/01/01",
    "2026-01-01T00",
    "2026-01-1",
    "２０２６-01-01",
    "2026-01-0a",
    "yesterday",
];

#[test]
fn wfst_ar_00096_calendar_dates_are_checked_at_read_level() {
    for date in VALID_DATES {
        let text = file_with_answer_date(date);
        assert!(store::read(&text).is_ok(), "{date} refused");
        assert!(
            store::read_import(&text).is_ok(),
            "{date} refused on import"
        );
    }
    for date in INVALID_DATES {
        let text = file_with_answer_date(date);
        let error = store::read(&text).expect_err(date);
        assert_eq!(error.line, 2, "{date}");
        assert!(error.problem.contains("date"), "{date}: {error}");
        assert!(
            store::read_import(&text).is_err(),
            "{date} accepted on import"
        );
    }
}

#[test]
fn wfst_ar_00096_invalid_date_in_state_file_refuses_every_command() {
    let app = App::new("state_bad_date");
    cli_support::approved_plan(&app);
    app.change(&[
        "finding",
        "record",
        "--agent",
        "tester",
        "--item",
        "Task-1",
        "--location",
        "src/a.rs",
        "--text",
        "Token in the log",
    ]);
    for (field, kind) in [("answer", "date="), ("finding", "date=")] {
        let original = app.state_text();
        let broken: String = original
            .lines()
            .map(|line| {
                if line.starts_with(&format!("{field}\t")) {
                    line.replace(&format!("{kind}{TODAY}"), &format!("{kind}2026-02-30"))
                } else {
                    line.to_owned()
                }
            })
            .map(|line| format!("{line}\n"))
            .collect();
        assert_ne!(broken, original, "{field}");
        fs::write(app.state(), &broken).unwrap();
        for args in [&["next"][..], &["finding", "list"][..]] {
            let outcome = app.refused(args, 422);
            assert!(outcome.stderr.contains("date"), "{}", outcome.stderr);
        }
        fs::write(app.state(), &original).unwrap();
    }
    assert_eq!(
        report::write(&app.plan()),
        fs::read_to_string(app.report()).unwrap()
    );
}

// Scenario n is in `tests/scenarios.rs`.
