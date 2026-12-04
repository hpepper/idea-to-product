//! Confirm cases for Task-3: the state file of WFST-STORY-00001 through the command line.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`:
//! WFST-AR-00011, WFST-AR-00013, WFST-AR-00016, WFST-AR-00018, WFST-AR-00019,
//! WFST-AR-00021 to WFST-AR-00023, WFST-AR-00041, WFST-AR-00044, WFST-AR-00048,
//! WFST-AR-00067, WFST-AR-00069, and WFST-AR-00096,
//! with WFST-STORY-00001-Criterion-3 to WFST-STORY-00001-Criterion-6
//! in `devtools/docs/USER_STORIES.md`.
//! The library tests in `tests/persistence.rs` check each rule on its own;
//! these cases run every command of the command line entry point against the files.
//! Each test name starts with the requirement ID it verifies.
//! All data is synthetic.

mod cli_support;

use cli_support::{App, approved_plan, tree};
use devtools::plan::Plan;
use devtools::report;

/// Every read-only command, with the flags it needs.
const READ_ONLY_COMMANDS: [&[&str]; 9] = [
    &["next"],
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
        "src/a.rs, fn a",
        "--text",
        "Token",
    ],
    &["finding", "list"],
];

/// State-changing commands that the fixture would accept, so that only the state file
/// can refuse them.
const CHANGE_COMMANDS: [&[&str]; 7] = [
    &["story", "add", "--id", "Story-9", "--increment", "Inc-1"],
    &["story", "defer", "--id", "Story-1"],
    &["task", "state", "--id", "Task-1", "--to", "in-progress"],
    &["req", "status", "--id", "Req-9", "--status", "draft"],
    &[
        "answer",
        "record",
        "--item",
        "Task-1",
        "--agent",
        "orchestrator",
        "--question",
        "Go?",
        "--answer",
        "Yes.",
    ],
    &[
        "question",
        "add",
        "--id",
        "Q-9",
        "--item",
        "Task-1",
        "--text",
        "Go?",
        "--option",
        "yes",
        "--default",
        "yes",
    ],
    &[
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
    ],
];

/// The approved plan of `approved_plan`, plus Task-2 of Story-1, which depends on Task-1.
fn fixture(app: &App) {
    approved_plan(app);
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
        "--depends",
        "Task-1",
        "--done-when",
        "Criterion-1",
    ]);
}

/// The 1-based number of the first line that starts with `prefix`.
fn line_number(text: &str, prefix: &str) -> usize {
    text.lines()
        .position(|line| line.starts_with(prefix))
        .unwrap_or_else(|| panic!("no line starts with {prefix:?}"))
        + 1
}

/// The text with the first line that starts with `prefix` passed through `edit`,
/// and the 1-based number of that line.
fn edited(text: &str, prefix: &str, edit: impl Fn(&str) -> String) -> (Vec<u8>, usize) {
    let number = line_number(text, prefix);
    let lines: String = text
        .lines()
        .enumerate()
        .map(|(index, line)| {
            let line = if index + 1 == number {
                edit(line)
            } else {
                line.to_owned()
            };
            format!("{line}\n")
        })
        .collect();
    (lines.into_bytes(), number)
}

/// The line with `from` replaced once by `to`; the edit must change the line.
fn replacing(from: &'static str, to: &'static str) -> impl Fn(&str) -> String {
    move |line| {
        assert!(line.contains(from), "{from:?} not in {line:?}");
        line.replacen(from, to, 1)
    }
}

/// Hand edits that make the state file invalid, one per kind of rule,
/// each with the line number the refusal must name.
fn invalid_edits(valid: &str) -> Vec<(&'static str, Vec<u8>, usize)> {
    let task = |id: &str| format!("task\tid={id}\t");
    let last_request = valid
        .lines()
        .rfind(|line| line.starts_with("request\t"))
        .unwrap();
    let line_count = valid.lines().count();
    let mut not_utf8 = valid.as_bytes().to_vec();
    let story_line = line_number(valid, "story\t");
    let story_start: usize = valid
        .lines()
        .take(story_line - 1)
        .map(|line| line.len() + 1)
        .sum();
    not_utf8.insert(story_start + 3, 0xFF);
    let (unknown_type, unknown_type_line) =
        edited(valid, "increment\t", |_| "milestone\tid=Inc-1".to_owned());
    let (bad_identifier, bad_identifier_line) = edited(
        valid,
        &task("Task-1"),
        replacing("done-when=Criterion-1", "done-when=Criterion 1"),
    );
    let (bad_text, bad_text_line) =
        edited(valid, "answer\t", replacing("text=Yes.", "text=Bell\u{7}"));
    let (missing_task, missing_task_line) = edited(
        valid,
        &task("Task-2"),
        replacing("depends=Task-1", "depends=Task-9"),
    );
    let (self_dependency, self_dependency_line) = edited(
        valid,
        &task("Task-2"),
        replacing("depends=Task-1", "depends=Task-2"),
    );
    let (cycle, cycle_line) = edited(
        valid,
        &task("Task-1"),
        replacing("depends=\t", "depends=Task-2\t"),
    );
    let (non_canonical, non_canonical_line) = edited(valid, "requirement\t", |_| {
        "requirement\tstatus=approved\treplaced-by=\tid=Req-1".to_owned()
    });
    let (bad_date, bad_date_line) = edited(valid, "answer\t", |line| {
        let date = line
            .split('\t')
            .find(|field| field.starts_with("date="))
            .unwrap();
        line.replacen(date, "date=2026-02-30", 1)
    });
    vec![
        (
            "unknown record type, WFST-AR-00019",
            unknown_type,
            unknown_type_line,
        ),
        (
            "last line without a line feed, WFST-AR-00019",
            valid.trim_end_matches('\n').as_bytes().to_vec(),
            line_count,
        ),
        (
            "identifier refused, WFST-AR-00021",
            bad_identifier,
            bad_identifier_line,
        ),
        ("text refused, WFST-AR-00021", bad_text, bad_text_line),
        (
            "dependency on a missing task, WFST-AR-00022",
            missing_task,
            missing_task_line,
        ),
        (
            "dependency on itself, WFST-AR-00041",
            self_dependency,
            self_dependency_line,
        ),
        (
            "line not as the tool writes it, WFST-AR-00044",
            non_canonical,
            non_canonical_line,
        ),
        (
            "cycle of task dependencies, WFST-AR-00048",
            cycle,
            cycle_line,
        ),
        (
            "request ID twice, WFST-AR-00067",
            format!("{valid}{last_request}\n").into_bytes(),
            line_count + 1,
        ),
        ("line not valid UTF-8, WFST-AR-00069", not_utf8, story_line),
        (
            "date not in the calendar, WFST-AR-00096",
            bad_date,
            bad_date_line,
        ),
    ]
}

/// WFST-STORY-00001-Criterion-4:
/// an application without a state file reads as an empty plan,
/// and no read-only command creates the state file or any other file.
#[test]
fn wfst_ar_00016_wfst_ar_00018_every_read_only_command_reads_an_empty_plan_and_creates_nothing() {
    let app = App::new("state_file_empty");
    assert_eq!(app.ok(&["revision"]), "Revision: 0\n");
    assert_eq!(app.ok(&["report"]), report::write(&Plan::default()));
    for command in READ_ONLY_COMMANDS {
        if command.get(1) == Some(&"show") {
            app.refused(command, 404);
        } else {
            app.ok(command);
        }
    }
    assert_eq!(app.tree(), vec!["app", "app/docs"]);
}

/// WFST-STORY-00001-Criterion-3 and Criterion-6:
/// a state file edited by hand into an invalid state is refused by every command,
/// with the line and a reason, and nothing changes.
#[test]
fn wfst_ar_00013_wfst_ar_00023_hand_edited_invalid_state_is_refused_by_every_command() {
    let app = App::new("state_file_invalid");
    fixture(&app);
    let valid = app.state_text();
    let files = tree(&app.docs());
    for (case, broken, line) in invalid_edits(&valid) {
        std::fs::write(app.state(), &broken).unwrap();
        for (index, command) in READ_ONLY_COMMANDS
            .iter()
            .chain(CHANGE_COMMANDS.iter())
            .enumerate()
        {
            let mut args = command.to_vec();
            let request = format!("Probe-{index}");
            if index >= READ_ONLY_COMMANDS.len() {
                args.extend(["--request", request.as_str()]);
            }
            // `refused` also checks that the state file and the report stay unchanged.
            let outcome = app.refused(&args, 422);
            assert!(
                // The colon keeps line 1 from matching a message about line 12.
                outcome.stderr.contains(&format!("line {line}:")),
                "{case}, {command:?}: {}",
                outcome.stderr
            );
        }
        assert_eq!(std::fs::read(app.state()).unwrap(), broken, "{case}");
        assert_eq!(tree(&app.docs()), files, "{case}");
    }
    // The valid file is accepted again, so each refusal came from the edit alone.
    std::fs::write(app.state(), &valid).unwrap();
    app.ok(&["next"]);
}

/// The lines only in `before` and the lines only in `after`,
/// after checking that the lines both hold keep their order.
fn line_diff(before: &str, after: &str) -> (Vec<String>, Vec<String>) {
    let before: Vec<&str> = before.lines().collect();
    let after: Vec<&str> = after.lines().collect();
    let removed: Vec<&str> = before
        .iter()
        .copied()
        .filter(|line| !after.contains(line))
        .collect();
    let added: Vec<&str> = after
        .iter()
        .copied()
        .filter(|line| !before.contains(line))
        .collect();
    let kept_before: Vec<&str> = before
        .iter()
        .copied()
        .filter(|line| !removed.contains(line))
        .collect();
    let kept_after: Vec<&str> = after
        .iter()
        .copied()
        .filter(|line| !added.contains(line))
        .collect();
    assert_eq!(kept_before, kept_after, "unchanged lines moved");
    let starts = |lines: Vec<&str>| {
        lines
            .iter()
            .map(|line| line.split('\t').take(2).collect::<Vec<_>>().join("\t"))
            .collect()
    };
    (starts(removed), starts(added))
}

/// WFST-STORY-00001-Criterion-5:
/// a line-based diff of the state file shows each changed item on its own lines,
/// and the request record of the command on one more line.
#[test]
fn wfst_ar_00011_line_diff_shows_each_changed_item_on_its_own_lines() {
    let app = App::new("state_file_diff");
    fixture(&app);
    let cases: [(&[&str], &[&str], &[&str]); 5] = [
        (
            &["task", "state", "--id", "Task-1", "--to", "in-progress"],
            &["task\tid=Task-1"],
            &["task\tid=Task-1"],
        ),
        (
            &["story", "add", "--id", "Story-2", "--increment", "Inc-1"],
            &[],
            &["story\tid=Story-2"],
        ),
        (
            &[
                "question",
                "add",
                "--id",
                "Q-1",
                "--item",
                "Task-2",
                "--text",
                "Go?",
                "--option",
                "yes",
                "--default",
                "yes",
            ],
            &[],
            &["question\tid=Q-1"],
        ),
        (
            &[
                "answer",
                "record",
                "--item",
                "Task-2",
                "--agent",
                "orchestrator",
                "--question",
                "Go?",
                "--answer",
                "Yes.",
                "--question-id",
                "Q-1",
            ],
            &["question\tid=Q-1"],
            &["answer\tdate=2026-11-30"],
        ),
        (
            &["req", "status", "--id", "Req-1", "--status", "retired"],
            &["requirement\tid=Req-1"],
            &["requirement\tid=Req-1"],
        ),
    ];
    for (index, (command, removed, added)) in cases.iter().enumerate() {
        let before = app.state_text();
        let request = format!("Diff-{index}");
        let mut args = command.to_vec();
        args.extend(["--request", request.as_str()]);
        app.ok(&args);
        let (was, now) = line_diff(&before, &app.state_text());
        let mut expected_added: Vec<String> = added.iter().map(|line| line.to_string()).collect();
        expected_added.push(format!("request\tid={request}"));
        assert_eq!(was, *removed, "{command:?}");
        assert_eq!(now, expected_added, "{command:?}");
    }
}
