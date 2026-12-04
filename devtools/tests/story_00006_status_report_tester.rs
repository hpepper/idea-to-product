//! Tester confirm tests of WFST-STORY-00006, the status report, for Task-10.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`: WFST-AR-00014, WFST-AR-00015,
//! WFST-AR-00047, WFST-AR-00052, WFST-AR-00085, WFST-AR-00086, WFST-AR-00163,
//! and WFST-FR-00130, for WFST-STORY-00006-Criterion-1 to Criterion-5
//! in `devtools/docs/USER_STORIES.md`.
//! The refusals that keep unsafe values out of the report are tested under their own IDs:
//! WFST-AR-00033 for identifiers, WFST-AR-00034 for text,
//! and WFST-AR-00096 with WFST-FR-00183 for an imported date.
//! The expected report lines are written out from the requirement text,
//! never computed with the escape function or the report writer of the tool.
//! Each test name starts with the requirement ID it verifies.
//! Every test works in a private test directory of `App`, DD-015.
//! All data is synthetic.

mod cli_support;

use std::fs;
use std::process::Command;

use cli_support::{App, approved_plan};

/// Markdown and HTML that a viewer would otherwise render, hide, or link.
const MARKUP: &str = r"<b>&amp; [x](http://example) `code` <!-- hidden --> \[y]";
/// `MARKUP` after the escapes of WFST-AR-00038 and then WFST-AR-00047, written by hand:
/// the backslash doubles first, then each `<`, `>`, and `&` becomes an entity,
/// and each bracket and backtick gets a backslash.
const ESCAPED: &str =
    r"&lt;b&gt;&amp;amp; \[x\](http://example) \`code\` &lt;!-- hidden --&gt; \\\[y\]";

fn report_text(app: &App) -> String {
    fs::read_to_string(app.report()).unwrap()
}

/// The item lines of one report part, without blank lines.
fn part<'a>(report: &'a str, heading: &str) -> Vec<&'a str> {
    let mut lines = report.lines().skip_while(|line| *line != heading);
    assert_eq!(lines.next(), Some(heading), "no part {heading}:\n{report}");
    lines
        .take_while(|line| !line.starts_with("## "))
        .filter(|line| !line.is_empty())
        .collect()
}

fn binary(app: &App, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_planstatemachine"))
        .args(args)
        .arg("--app")
        .arg(app.path())
        .output()
        .unwrap()
}

// WFST-STORY-00006-Criterion-1 and WFST-AR-00014, through the real binary.

#[test]
fn wfst_ar_00014_binary_change_rewrites_stale_report_in_app_docs() {
    let app = App::new("tester_story6_binary_change");
    approved_plan(&app);
    fs::write(app.report(), "# Stale report\n").unwrap();
    let output = binary(
        &app,
        &[
            "story",
            "add",
            "--id",
            "Story-2",
            "--increment",
            "Inc-1",
            "--request",
            "Binary-1",
            "--by",
            "planner",
        ],
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = report_text(&app);
    assert!(text.starts_with("# Plan Status\n"), "{text}");
    let stories = part(&text, "## Stories");
    assert!(stories[1].starts_with("- Story-2: "), "{stories:?}");
    // The report sits in the docs directory of the application, and nothing else is left.
    let mut entries: Vec<String> = fs::read_dir(app.docs())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    entries.sort();
    assert_eq!(entries, ["PLAN_STATE.txt", "PLAN_STATUS.md"]);
}

// WFST-STORY-00006-Criterion-2 and WFST-AR-00085: increments with their done state.

#[test]
fn wfst_ar_00085_increment_done_state_follows_story_acceptance() {
    let app = App::new("tester_story6_increment_done");
    approved_plan(&app);
    app.change(&["story", "add", "--id", "Story-2", "--increment", "Inc-2"]);
    for to in ["in-progress", "verified", "done"] {
        app.change(&["task", "state", "--id", "Task-1", "--to", to]);
    }
    assert_eq!(
        part(&report_text(&app), "## Increments"),
        ["- Inc-1: not done", "- Inc-2: not done"]
    );
    app.change(&[
        "acceptance",
        "record",
        "--story",
        "Story-1",
        "--result",
        "passed",
    ]);
    let text = report_text(&app);
    assert_eq!(
        part(&text, "## Increments"),
        ["- Inc-1: done", "- Inc-2: not done"]
    );
    assert!(
        part(&text, "## Requirement Coverage")[0]
            .starts_with("- Req-1: implemented, verified, covering tasks Task-1 done"),
        "{text}"
    );
}

// WFST-STORY-00006-Criterion-4, WFST-AR-00047, and WFST-AR-00086:
// each free text field, given on the command line, shows the hand-escaped text.

#[test]
fn wfst_ar_00047_wfst_ar_00086_each_field_line_matches_hand_escaped_text() {
    let app = App::new("tester_story6_hand_escaped");
    approved_plan(&app);
    let with = |label: &str| format!("{label} {MARKUP}");
    app.change(&["task", "state", "--id", "Task-1", "--to", "in-progress"]);
    app.change(&[
        "task",
        "state",
        "--id",
        "Task-1",
        "--to",
        "waiting",
        "--reason",
        &with("Wait"),
        "--finding",
        &with("Review"),
    ]);
    app.change(&[
        "question",
        "add",
        "--id",
        "Q-1",
        "--item",
        "Task-1",
        "--text",
        &with("Text"),
        "--option",
        &with("Option"),
        "--default",
        &with("Option"),
    ]);
    app.change(&[
        "answer",
        "record",
        "--item",
        "Task-1",
        "--agent",
        &with("Agent"),
        "--question",
        &with("Question"),
        "--answer",
        &format!("{}\nline 2", with("Answer")),
    ]);
    for text in ["One", "Two"] {
        app.change(&[
            "finding",
            "record",
            "--agent",
            &with("Reporter"),
            "--item",
            "Task-1",
            "--location",
            &with("Location"),
            "--text",
            &with(text),
        ]);
    }
    app.change(&[
        "finding",
        "close",
        "--id",
        "Finding-1",
        "--reason",
        &with("Closed"),
    ]);
    app.change(&[
        "finding",
        "close",
        "--id",
        "Finding-2",
        "--reason",
        &with("Closed"),
    ]);
    app.change(&[
        "finding",
        "reopen",
        "--id",
        "Finding-2",
        "--reason",
        &with("Reopened"),
    ]);
    let text = report_text(&app);
    let e = ESCAPED;
    assert_eq!(
        part(&text, "## Tasks"),
        [format!(
            "- Task-1: waiting, story Story-1, story, increment Inc-1, depends on none, \
             waits: Wait {e}, open review finding: Review {e}"
        )],
        "{text}"
    );
    assert_eq!(
        part(&text, "## Pending Questions"),
        [format!(
            "- Q-1 about Task-1: Text {e} Options: Option {e}. Default: Option {e}."
        )],
        "{text}"
    );
    let answers = part(&text, "## Answers");
    assert_eq!(answers.len(), 2, "{text}");
    assert!(
        answers[1].ends_with(&format!(
            ", Agent {e}, about Task-1: Question {e} Answer: Answer {e}\\nline 2"
        )),
        "{}",
        answers[1]
    );
    let findings = part(&text, "## Security Findings");
    assert_eq!(findings.len(), 2, "{text}");
    assert!(
        findings[0].starts_with(&format!("- Finding-1, closed: Closed {e}, ")),
        "{}",
        findings[0]
    );
    assert!(
        findings[1].starts_with(&format!("- Finding-2, reopened: Reopened {e}, ")),
        "{}",
        findings[1]
    );
    for (finding, label) in findings.iter().zip(["One", "Two"]) {
        assert!(
            finding.ends_with(&format!(
                ", Reporter {e}, about Task-1 at Location {e}: {label} {e}"
            )),
            "{finding}"
        );
    }
    // The next work line names the wait reason only when the plan waits; here it asks.
    assert_eq!(
        part(&text, "## Next Work"),
        ["- Ask product owner: pending questions Q-1"]
    );
}

// WFST-STORY-00006-Criterion-4, security: values that could break a line or hide text
// never reach the report, so the report keeps its structure.
// Text with control or format characters is refused by WFST-AR-00034,
// and markup in an identifier by WFST-AR-00033.

#[test]
fn wfst_ar_00033_wfst_ar_00034_markup_in_identifiers_and_hidden_characters_are_refused() {
    let app = App::new("tester_story6_refused_values");
    approved_plan(&app);
    app.change(&["task", "state", "--id", "Task-1", "--to", "in-progress"]);
    for reason in [
        "line\nfeed",
        "carriage\rreturn",
        "right\u{202e}to left",
        "line\u{2028}separator",
        "\u{200b}",
    ] {
        let args = ["task", "state", "--id", "Task-1", "--to", "waiting"];
        let mut args = args.to_vec();
        args.extend(["--reason", reason, "--request", "Probe-1"]);
        app.refused(&args, 400);
    }
    // Item keys are identifiers, so markup in an item key is refused, not shown.
    for item in ["<b>x</b>", "[x](http://example)", "Task-1\n## Tasks", "`x`"] {
        app.refused(
            &[
                "answer",
                "record",
                "--item",
                item,
                "--agent",
                "orchestrator",
                "--question",
                "Q?",
                "--answer",
                "A.",
                "--request",
                "Probe-2",
            ],
            400,
        );
    }
}

/// WFST-AR-00096 through WFST-FR-00183: an imported answer date that is not `YYYY-MM-DD`
/// is refused, so markup in a date never reaches the report.
#[test]
fn wfst_ar_00096_wfst_fr_00183_import_with_markup_in_answer_date_is_refused() {
    let app = App::new("tester_story6_import_date");
    let import = app.root.join("import.txt");
    fs::write(
        &import,
        "planstatemachine-state 1\n\
         answer\tdate=<b>2026-11-30</b>\tagent=orchestrator\titem=plan\tapproves=no\t\
         question=Go?\ttext=Yes.\n",
    )
    .unwrap();
    let outcome = app.run(&[
        "import",
        "--file",
        &import.display().to_string(),
        "--request",
        "Import-1",
    ]);
    assert_eq!(outcome.exit, 4, "{outcome:?}");
    assert!(
        outcome
            .stderr
            .starts_with("422 Unprocessable Content: import file line 2: field date "),
        "{}",
        outcome.stderr
    );
    assert!(!app.state().exists());
    assert!(!app.report().exists());
}

// WFST-STORY-00006-Criterion-5, WFST-AR-00163, and WFST-AR-00052: a failed report rename.
// No test can make the rename of the staged report fail without a hook in the tool,
// so the end-to-end exit status 2 is tested with a failed directory sync in
// `command_line.rs`, and this test pins the message of the shared error for a rename,
// which `finish_save` in `src/cli.rs` writes after `202 Accepted: `:
// the message names the rename and the report file.

#[test]
fn wfst_ar_00163_wfst_ar_00052_failed_report_rename_message_names_the_write() {
    use devtools::files::StoreError;
    let staged = std::path::PathBuf::from("/synthetic/app/docs/.PLAN_STATUS.md.tmp");
    let error = StoreError::StateSavedReportFailed(Box::new(StoreError::Io {
        action: "rename",
        path: staged,
        source: std::io::Error::from(std::io::ErrorKind::IsADirectory),
    }));
    let line = error.to_string();
    assert!(
        line.starts_with(
            "the state was saved, but the status report or the directory sync \
             failed: cannot rename /synthetic/app/docs/.PLAN_STATUS.md.tmp: "
        ),
        "{line}"
    );
    assert_eq!(line.lines().count(), 1, "{line}");
}

// WFST-FR-00130: the report command writes no file, not even over a stale report.

#[test]
fn wfst_fr_00130_report_command_leaves_a_stale_report_file_unchanged() {
    let app = App::new("tester_story6_report_command");
    approved_plan(&app);
    app.change(&["task", "state", "--id", "Task-1", "--to", "in-progress"]);
    let stale = "# Stale report\n";
    fs::write(app.report(), stale).unwrap();
    let modified = fs::metadata(app.report()).unwrap().modified().unwrap();
    let state = fs::read(app.state()).unwrap();
    let before = app.tree();
    let output = binary(&app, &["report"]);
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty());
    let printed = String::from_utf8(output.stdout).unwrap();
    assert!(
        part(&printed, "## Tasks")[0].starts_with("- Task-1: in-progress,"),
        "{printed}"
    );
    assert_eq!(report_text(&app), stale);
    assert_eq!(
        fs::metadata(app.report()).unwrap().modified().unwrap(),
        modified
    );
    assert_eq!(fs::read(app.state()).unwrap(), state);
    assert_eq!(app.tree(), before);
}
