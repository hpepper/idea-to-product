//! Confirm tests of WFST-STORY-00006, the status report, through the command line.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`: WFST-AR-00014, WFST-AR-00015,
//! WFST-AR-00047, WFST-AR-00085, and WFST-AR-00086, for WFST-STORY-00006-Criterion-1 to
//! Criterion-4 in `devtools/docs/USER_STORIES.md`.
//! The other requirements of the story have their tests in `status_report.rs`,
//! `persistence.rs`, `findings.rs`, `command_line.rs`, `command_replay.rs`,
//! `requirement_coverage_tasks.rs`, and `covering_tasks_acceptance.rs`;
//! these tests add the cases those files miss.
//! Criterion-5 is tested in `command_line.rs`, next to the helper that makes the sync fail.
//! Each test name starts with the requirement ID it verifies.
//! Every test works in a private test directory of `App`, DD-015.
//! All data is synthetic.

mod cli_support;

use std::collections::BTreeSet;
use std::fs;

use cli_support::{App, CHANGE_COMMANDS, approved_plan};
use devtools::report::GENERATED_LINE;

/// Text that a stale report holds, so that a command that skips the report is caught.
const STALE_REPORT: &str = "# Stale report\n\nThe tool did not write this file.\n";

/// The headings of the report parts of WFST-AR-00085, in the required order.
const PARTS: [&str; 8] = [
    "## Next Work",
    "## Pending Questions",
    "## Increments",
    "## Stories",
    "## Tasks",
    "## Requirement Coverage",
    "## Answers",
    "## Security Findings",
];

/// Markdown and HTML that a viewer would otherwise render, hide, or link.
const MARKUP: &str = r"<b>&amp; [x](http://example) `code` <!-- hidden --> \[y]";
/// Line feeds, which only the answer text may hold, that would otherwise start a new part.
const NEW_PART: &str = "\n## Tasks\n- Task-99: done";

/// The import file of the first command: an approved plan with Req-1, Story-1, and Task-1.
const IMPORT: &str = "planstatemachine-state 1\n\
    increment\tid=Inc-1\n\
    requirement\tstatus=approved\tid=Req-1\n\
    story\tid=Story-1\tincrement=Inc-1\tplacement=active\tacceptance=pending\tfailed=0\n\
    task\tid=Task-1\tstory=Story-1\tkind=story\tincrement=Inc-1\tdone-when=Criterion-1\tcovers=Req-1\tstate=planned\n\
    answer\tdate=2026-11-30\tagent=orchestrator\titem=plan\tapproves=yes\tquestion=Approve the plan?\ttext=Yes.\n";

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

// WFST-STORY-00006-Criterion-1 and WFST-AR-00014: every change command regenerates the report.

#[test]
fn wfst_ar_00014_each_change_command_kind_rewrites_a_stale_report() {
    let app = App::new("story_00006_each_change_command");
    let import_file = app.root.join("import.txt");
    fs::write(&import_file, IMPORT).unwrap();
    let import_path = import_file.display().to_string();
    let commands: Vec<Vec<&str>> = vec![
        vec!["import", "--file", &import_path],
        vec!["req", "status", "--id", "Req-2", "--status", "draft"],
        vec!["story", "add", "--id", "Story-2", "--increment", "Inc-1"],
        vec!["story", "defer", "--id", "Story-2"],
        vec![
            "story",
            "bring-back",
            "--id",
            "Story-2",
            "--increment",
            "Inc-2",
        ],
        vec![
            "task",
            "add",
            "--id",
            "Task-2",
            "--story",
            "Story-2",
            "--kind",
            "story",
            "--increment",
            "Inc-2",
            "--done-when",
            "Criterion-1",
        ],
        vec!["task", "update", "--id", "Task-2", "--covers", "Req-1"],
        vec!["task", "state", "--id", "Task-1", "--to", "in-progress"],
        vec!["task", "state", "--id", "Task-1", "--to", "verified"],
        vec!["task", "state", "--id", "Task-1", "--to", "done"],
        vec![
            "acceptance",
            "record",
            "--story",
            "Story-1",
            "--result",
            "passed",
        ],
        vec!["story", "reopen", "--id", "Story-1", "--recheck", "Req-1"],
        vec!["story", "add", "--id", "Story-3", "--increment", "Inc-2"],
        vec!["story", "retire", "--id", "Story-3"],
        vec![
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
        ],
        vec![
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
        ],
        vec![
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
        ],
        vec!["finding", "close", "--id", "Finding-1", "--reason", "Fixed"],
        vec!["finding", "reopen", "--id", "Finding-1", "--reason", "Back"],
    ];
    let mut kinds = BTreeSet::new();
    for args in &commands {
        if app.report().exists() {
            fs::write(app.report(), STALE_REPORT).unwrap();
        }
        app.change(args);
        app.assert_report_current();
        let words: Vec<&str> = args
            .iter()
            .copied()
            .take_while(|arg| !arg.starts_with("--"))
            .collect();
        kinds.insert(words.join(" "));
    }
    // A change command added to the tool without a case here fails this test.
    let expected: BTreeSet<String> = CHANGE_COMMANDS.iter().map(|c| (*c).to_owned()).collect();
    assert_eq!(kinds, expected);
}

#[test]
fn wfst_ar_00014_report_shows_the_new_state_after_a_change() {
    let app = App::new("story_00006_new_state");
    approved_plan(&app);
    assert!(
        part(&report_text(&app), "## Tasks")[0].starts_with("- Task-1: planned,"),
        "{}",
        report_text(&app)
    );
    app.change(&["task", "state", "--id", "Task-1", "--to", "in-progress"]);
    let text = report_text(&app);
    assert!(
        part(&text, "## Tasks")[0].starts_with("- Task-1: in-progress,"),
        "{text}"
    );
    assert_eq!(
        part(&text, "## Requirement Coverage"),
        ["- Req-1: not implemented, not verified, covering tasks Task-1 in-progress"]
    );
    assert_eq!(
        part(&text, "## Next Work"),
        ["- Hand off to developer: task Task-1"]
    );
}

// WFST-STORY-00006-Criterion-2 and WFST-AR-00085: every part, in order, with content.

/// A plan with an item in every part of the report.
fn full_plan(app: &App) {
    approved_plan(app);
    app.change(&["story", "add", "--id", "Story-2", "--increment", "Inc-2"]);
    app.change(&[
        "task",
        "add",
        "--id",
        "Task-2",
        "--story",
        "Story-2",
        "--kind",
        "defect",
        "--increment",
        "Inc-2",
        "--depends",
        "Task-1",
    ]);
    app.change(&["task", "state", "--id", "Task-1", "--to", "in-progress"]);
    app.change(&[
        "task",
        "state",
        "--id",
        "Task-1",
        "--to",
        "waiting",
        "--reason",
        "Waits for the vendor",
        "--finding",
        "Missing test",
    ]);
    app.change(&[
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
    app.change(&[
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
    ]);
}

#[test]
fn wfst_ar_00085_report_file_holds_every_part_in_order() {
    let app = App::new("story_00006_every_part");
    full_plan(&app);
    let text = report_text(&app);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[2], GENERATED_LINE);
    let headings: Vec<&str> = lines
        .iter()
        .copied()
        .filter(|line| line.starts_with("## "))
        .collect();
    assert_eq!(headings, PARTS);
    assert_eq!(
        part(&text, "## Next Work"),
        ["- Ask product owner: pending questions Q-1"]
    );
    assert_eq!(
        part(&text, "## Pending Questions"),
        ["- Q-1 about Task-1: Split it? Options: yes, no. Default: no."]
    );
    assert_eq!(
        part(&text, "## Increments"),
        ["- Inc-1: not done", "- Inc-2: not done"]
    );
    let stories = part(&text, "## Stories");
    assert!(
        stories[0].starts_with("- Story-1: waiting, increment Inc-1"),
        "{stories:?}"
    );
    assert!(
        stories[1].starts_with("- Story-2: planned, increment Inc-2"),
        "{stories:?}"
    );
    assert_eq!(
        part(&text, "## Tasks"),
        [
            "- Task-1: waiting, story Story-1, story, increment Inc-1, depends on none, \
             waits: Waits for the vendor, open review finding: Missing test",
            "- Task-2: planned, story Story-2, defect, increment Inc-2, depends on Task-1",
        ]
    );
    assert_eq!(
        part(&text, "## Requirement Coverage"),
        ["- Req-1: not implemented, not verified, covering tasks Task-1 waiting"]
    );
    let answers = part(&text, "## Answers");
    assert_eq!(answers.len(), 1);
    assert!(
        answers[0].contains("about plan, approves the plan"),
        "{answers:?}"
    );
    let findings = part(&text, "## Security Findings");
    assert_eq!(findings.len(), 1);
    assert!(
        findings[0].starts_with("- Finding-1, open, ")
            && findings[0].ends_with("about Task-1 at src/a.rs, fn load: Token in the log"),
        "{findings:?}"
    );
}

// WFST-STORY-00006-Criterion-3 and WFST-AR-00015: the generated-file line in the file.

#[test]
fn wfst_ar_00015_report_file_states_it_is_generated_and_not_edited_by_hand() {
    let app = App::new("story_00006_generated_line");
    approved_plan(&app);
    let text = report_text(&app);
    assert!(
        text.starts_with(&format!("# Plan Status\n\n{GENERATED_LINE}\n")),
        "{text}"
    );
    assert!(GENERATED_LINE.contains("Generated by planstatemachine"));
    assert!(GENERATED_LINE.contains("Do not edit this file by hand"));
    // The `report` command shows the same line, so a reader of either output sees it.
    let printed = app.ok(&["report"]);
    assert_eq!(printed, text);
}

// WFST-STORY-00006-Criterion-4, WFST-AR-00047, and WFST-AR-00086:
// free text given on the command line cannot change the report structure.

#[test]
fn wfst_ar_00047_wfst_ar_00086_command_line_free_text_cannot_change_the_report_structure() {
    let app = App::new("story_00006_escaped_free_text");
    approved_plan(&app);
    let text_with = |label: &str| format!("{label} {MARKUP}");
    app.change(&["task", "state", "--id", "Task-1", "--to", "in-progress"]);
    app.change(&[
        "task",
        "state",
        "--id",
        "Task-1",
        "--to",
        "waiting",
        "--reason",
        &text_with("Wait"),
        "--finding",
        &text_with("Review"),
    ]);
    app.change(&[
        "question",
        "add",
        "--id",
        "Q-1",
        "--item",
        "Task-1",
        "--text",
        &text_with("Text"),
        "--option",
        &text_with("Option"),
        "--option",
        &text_with("Default"),
        "--default",
        &text_with("Default"),
    ]);
    app.change(&[
        "answer",
        "record",
        "--item",
        "Task-1",
        "--agent",
        &text_with("Agent"),
        "--question",
        &text_with("Question"),
        "--answer",
        &format!("{}{NEW_PART}", text_with("Answer")),
    ]);
    for finding in ["Finding-1", "Finding-2"] {
        app.change(&[
            "finding",
            "record",
            "--agent",
            &text_with("Reporter"),
            "--item",
            "Task-1",
            "--location",
            &text_with("Location"),
            "--text",
            &text_with(finding),
        ]);
    }
    app.change(&[
        "finding",
        "close",
        "--id",
        "Finding-1",
        "--reason",
        &text_with("Closed"),
    ]);
    app.change(&[
        "finding",
        "close",
        "--id",
        "Finding-2",
        "--reason",
        &text_with("Closed"),
    ]);
    app.change(&[
        "finding",
        "reopen",
        "--id",
        "Finding-2",
        "--reason",
        &text_with("Reopened"),
    ]);
    let text = report_text(&app);

    // The structure stays: the title, the generated line, and the eight parts.
    let headings: Vec<&str> = text.lines().filter(|line| line.starts_with('#')).collect();
    let mut expected = vec!["# Plan Status"];
    expected.extend(PARTS);
    assert_eq!(headings, expected, "{text}");
    assert!(
        !text.lines().any(|line| line.starts_with("- Task-99")),
        "{text}"
    );
    assert_eq!(part(&text, "## Tasks").len(), 1, "{text}");
    assert_eq!(part(&text, "## Pending Questions").len(), 1, "{text}");
    assert_eq!(part(&text, "## Answers").len(), 2, "{text}");
    assert_eq!(part(&text, "## Security Findings").len(), 2, "{text}");

    // No markup is left: no angle bracket, every `&` starts an entity,
    // and every bracket or backtick follows an odd number of backslashes.
    assert!(!text.contains('<') && !text.contains('>'), "{text}");
    for (index, c) in text.char_indices() {
        match c {
            '&' => assert!(
                ["&lt;", "&gt;", "&amp;"]
                    .iter()
                    .any(|entity| text[index..].starts_with(entity)),
                "bare & at {index}:\n{text}"
            ),
            '[' | ']' | '`' => {
                let backslashes = text[..index]
                    .chars()
                    .rev()
                    .take_while(|c| *c == '\\')
                    .count();
                assert_eq!(backslashes % 2, 1, "unescaped {c} at {index}:\n{text}");
            }
            _ => {}
        }
    }

    // Each field shows the escaped text, so the viewer shows the text as typed.
    let escaped = devtools::report::escape_free_text(MARKUP);
    for label in [
        "Wait",
        "Review",
        "Text",
        "Option",
        "Default",
        "Agent",
        "Question",
        "Answer",
        "Reporter",
        "Location",
        "Finding-1",
        "Finding-2",
        "Closed",
        "Reopened",
    ] {
        assert!(
            text.contains(&format!("{label} {escaped}")),
            "{label} is not escaped:\n{text}"
        );
    }
    let new_part = devtools::report::escape_free_text(NEW_PART);
    assert_eq!(new_part, r"\n## Tasks\n- Task-99: done");
    assert!(
        text.contains(&format!("Answer {escaped}{new_part}\n")),
        "the answer is not one escaped line:\n{text}"
    );
}
