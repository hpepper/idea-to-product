//! Security findings, through the command line and the library.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`:
//! WFST-FR-00160 to WFST-FR-00178, WFST-AR-00116, WFST-AR-00085 to WFST-AR-00088,
//! and WFST-AR-00093.
//! Design: DD-001 for the finding record, DD-011 for the commands.
//! Each test name starts with the requirement ID it verifies.
//! Tests marked `ignore` prove an open defect; run them with `cargo test -- --ignored`.
//! All data is synthetic.

mod cli_support;

use std::fs;

use cli_support::{App, TODAY, approved_plan};
use devtools::report;

const R: &str = "--request";
const LOCATION: &str = "src/db.rs:42";
const TEXT: &str = "SQL text built with format!";

fn record(app: &App, item: &str, location: &str, text: &str) -> String {
    app.change(&[
        "finding",
        "record",
        "--agent",
        "tester",
        "--item",
        item,
        "--location",
        location,
        "--text",
        text,
    ])
}

/// Approved plan with Story-1 and Task-1, plus Story-2 and Task-2.
fn fixture(app: &App) {
    approved_plan(app);
    app.change(&["story", "add", "--id", "Story-2", "--increment", "Inc-1"]);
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
}

fn finding_lines(output: &str) -> Vec<&str> {
    output
        .lines()
        .filter(|line| line.starts_with("Finding: "))
        .collect()
}

// WFST-FR-00160, WFST-FR-00163, WFST-FR-00164, WFST-FR-00167: recording.

#[test]
fn wfst_fr_00160_wfst_fr_00164_new_finding_is_stored_and_its_id_written_first() {
    let app = App::new("record_new");
    fixture(&app);
    let next = app.ok(&["next"]);
    let output = record(&app, "Task-1", LOCATION, TEXT);
    assert_eq!(
        output,
        format!(
            "Finding: Finding-1\tstatus: open\trecorded: new\titem: Task-1\t\
             location: {LOCATION}\tagent: tester\tdate: {TODAY}\ttext: {TEXT}\n{next}"
        )
    );
    let plan = app.plan();
    let finding = &plan.findings()[0];
    assert_eq!(finding.id.as_str(), "Finding-1");
    assert_eq!(finding.agent.as_str(), "tester");
    assert_eq!(finding.item_key.as_str(), "Task-1");
    assert_eq!(finding.location.as_str(), LOCATION);
    assert_eq!(finding.text.as_str(), TEXT);
    assert_eq!(finding.date.as_str(), TODAY);
    assert!(finding.closed.is_none() && finding.reopened.is_none());
    app.assert_report_current();
}

#[test]
fn wfst_fr_00163_findings_are_numbered_from_one() {
    let app = App::new("record_numbers");
    fixture(&app);
    for (index, location) in ["src/a.rs", "src/b.rs", "src/c.rs"].iter().enumerate() {
        let output = record(&app, "Task-1", location, TEXT);
        let expected = format!("Finding: Finding-{}\t", index + 1);
        assert!(output.starts_with(&expected), "{output}");
    }
    // A closed finding keeps its number, so the next one counts on.
    app.change(&["finding", "close", "--id", "Finding-3", "--reason", "Fixed"]);
    assert!(record(&app, "Task-1", "src/d.rs", TEXT).starts_with("Finding: Finding-4\t"));
}

#[test]
fn wfst_fr_00167_finding_is_stamped_with_today() {
    let app = App::new("record_date");
    fixture(&app);
    record(&app, "Task-1", LOCATION, TEXT);
    let list = app.ok(&["finding", "list"]);
    assert!(list.contains(&format!("\tdate: {TODAY}\t")), "{list}");
}

// WFST-FR-00161, WFST-FR-00162, WFST-FR-00165: the same finding.

#[test]
fn wfst_fr_00161_wfst_fr_00165_same_location_and_text_is_already_recorded() {
    let app = App::new("record_same");
    fixture(&app);
    record(&app, "Task-1", LOCATION, TEXT);
    let state_findings = app.plan().findings().to_vec();
    // Another agent and item, the same location and text.
    let output = app.change(&[
        "finding",
        "record",
        "--agent",
        "reviewer",
        "--item",
        "Story-2",
        "--location",
        LOCATION,
        "--text",
        TEXT,
    ]);
    let lines = finding_lines(&output);
    assert_eq!(lines.len(), 1, "{output}");
    assert!(
        lines[0].starts_with("Finding: Finding-1\tstatus: open\trecorded: already recorded\t"),
        "{output}"
    );
    assert!(output.ends_with(&app.ok(&["next"])), "{output}");
    assert_eq!(app.plan().findings(), state_findings.as_slice());
}

#[test]
fn wfst_fr_00161_closed_finding_is_the_same_finding() {
    let app = App::new("record_same_closed");
    fixture(&app);
    record(&app, "Task-1", LOCATION, TEXT);
    app.change(&["finding", "close", "--id", "Finding-1", "--reason", "Fixed"]);
    let output = record(&app, "Task-1", LOCATION, TEXT);
    assert!(
        output.starts_with("Finding: Finding-1\tstatus: closed\trecorded: already recorded\t"),
        "{output}"
    );
    assert_eq!(app.plan().findings().len(), 1);
}

#[test]
fn wfst_fr_00161_location_and_text_must_both_match_exactly() {
    let app = App::new("record_different");
    fixture(&app);
    record(&app, "Task-1", LOCATION, TEXT);
    for (location, text) in [
        ("src/db.rs:43", TEXT),
        (LOCATION, "SQL text built with format"),
        (LOCATION, "sql text built with format!"),
        ("src/db.rs:42 ", TEXT),
    ] {
        let output = record(&app, "Task-1", location, text);
        assert!(
            output.contains("recorded: new"),
            "{location} {text}: {output}"
        );
    }
    assert_eq!(app.plan().findings().len(), 5);
}

#[test]
fn wfst_fr_00162_finding_find_answers_id_and_status_or_none() {
    let app = App::new("find");
    fixture(&app);
    let args = ["finding", "find", "--location", LOCATION, "--text", TEXT];
    assert_eq!(app.ok(&args), "Finding: none\n");
    record(&app, "Task-1", LOCATION, TEXT);
    assert!(
        app.ok(&args)
            .starts_with("Finding: Finding-1\tstatus: open\t")
    );
    app.change(&["finding", "close", "--id", "Finding-1", "--reason", "Fixed"]);
    assert!(
        app.ok(&args)
            .starts_with("Finding: Finding-1\tstatus: closed\t")
    );
    assert_eq!(
        app.ok(&[
            "finding",
            "find",
            "--location",
            LOCATION,
            "--text",
            "Other text"
        ]),
        "Finding: none\n"
    );
}

#[test]
fn wfst_fr_00162_find_on_missing_state_file_creates_nothing() {
    let app = App::new("find_empty");
    assert_eq!(
        app.ok(&["finding", "find", "--location", LOCATION, "--text", TEXT]),
        "Finding: none\n"
    );
    assert_eq!(app.ok(&["finding", "list"]), "Findings: none\n");
    assert_eq!(app.tree(), vec!["app", "app/docs"]);
}

// WFST-FR-00166 and WFST-FR-00177: the item.

#[test]
fn wfst_fr_00166_item_must_be_a_task_or_story() {
    let app = App::new("record_item");
    fixture(&app);
    for item in ["Req-1", "plan", "Task-9", "Story-9", "Inc-1"] {
        let outcome = app.refused(
            &[
                "finding",
                "record",
                "--agent",
                "tester",
                "--item",
                item,
                "--location",
                LOCATION,
                "--text",
                TEXT,
                R,
                "Probe-1",
            ],
            404,
        );
        assert!(outcome.stderr.contains(item), "{}", outcome.stderr);
    }
    assert!(app.plan().findings().is_empty());
}

#[test]
fn wfst_fr_00166_wfst_fr_00177_any_state_and_retired_items_are_accepted() {
    let app = App::new("record_retired");
    fixture(&app);
    app.change(&["story", "add", "--id", "Story-3", "--increment", "Inc-1"]);
    app.change(&["story", "defer", "--id", "Story-3"]);
    app.change(&["story", "retire", "--id", "Story-2"]);
    for to in ["in-progress", "verified", "done"] {
        app.change(&["task", "state", "--id", "Task-1", "--to", to]);
    }
    for (index, item) in ["Task-2", "Story-2", "Story-3", "Task-1", "Story-1"]
        .iter()
        .enumerate()
    {
        let output = record(&app, item, &format!("src/{index}.rs"), TEXT);
        assert!(output.contains("recorded: new"), "{item}: {output}");
    }
}

// WFST-FR-00168 to WFST-FR-00171 and WFST-FR-00174 to WFST-FR-00176: close and reopen.

#[test]
fn wfst_fr_00168_close_sets_closed_and_stores_the_reason() {
    let app = App::new("close");
    fixture(&app);
    record(&app, "Task-1", LOCATION, TEXT);
    let output = app.change(&[
        "finding",
        "close",
        "--id",
        "Finding-1",
        "--reason",
        "Fixed in Task-2",
    ]);
    assert!(
        output.starts_with("Finding: Finding-1\tstatus: closed\t")
            && output.contains("\treason: Fixed in Task-2\n"),
        "{output}"
    );
    let plan = app.plan();
    assert_eq!(
        plan.findings()[0].closed.as_ref().unwrap().as_str(),
        "Fixed in Task-2"
    );
}

#[test]
fn wfst_fr_00168_wfst_fr_00174_close_drops_reopen_reason_and_reopen_drops_close_reason() {
    let app = App::new("close_reopen");
    fixture(&app);
    record(&app, "Task-1", LOCATION, TEXT);
    app.change(&["finding", "close", "--id", "Finding-1", "--reason", "Fixed"]);
    let output = app.change(&[
        "finding",
        "reopen",
        "--id",
        "Finding-1",
        "--reason",
        "Regressed",
    ]);
    assert!(
        output.starts_with("Finding: Finding-1\tstatus: open\t"),
        "{output}"
    );
    assert!(
        output.contains("\treopened: Regressed\n") && !output.contains("reason: Fixed"),
        "{output}"
    );
    let finding = app.plan().findings()[0].clone();
    assert!(finding.closed.is_none());
    assert_eq!(finding.reopened.unwrap().as_str(), "Regressed");
    app.change(&[
        "finding",
        "close",
        "--id",
        "Finding-1",
        "--reason",
        "Fixed again",
    ]);
    let finding = app.plan().findings()[0].clone();
    assert_eq!(finding.closed.unwrap().as_str(), "Fixed again");
    assert!(finding.reopened.is_none());
}

#[test]
fn wfst_fr_00169_wfst_fr_00175_unknown_finding_is_not_found() {
    let app = App::new("close_unknown");
    fixture(&app);
    record(&app, "Task-1", LOCATION, TEXT);
    for command in ["close", "reopen"] {
        app.refused(
            &[
                "finding",
                command,
                "--id",
                "Finding-9",
                "--reason",
                "Why",
                R,
                "Probe-1",
            ],
            404,
        );
        app.refused(
            &[
                "finding", command, "--id", "Task-1", "--reason", "Why", R, "Probe-1",
            ],
            404,
        );
    }
}

#[test]
fn wfst_fr_00170_closing_a_closed_finding_is_a_conflict() {
    let app = App::new("close_twice");
    fixture(&app);
    record(&app, "Task-1", LOCATION, TEXT);
    app.change(&["finding", "close", "--id", "Finding-1", "--reason", "Fixed"]);
    app.refused(
        &[
            "finding",
            "close",
            "--id",
            "Finding-1",
            "--reason",
            "Fixed again",
            R,
            "Probe-1",
        ],
        409,
    );
    assert_eq!(
        app.plan().findings()[0].closed.as_ref().unwrap().as_str(),
        "Fixed"
    );
}

#[test]
fn wfst_fr_00176_reopening_an_open_finding_is_a_conflict() {
    let app = App::new("reopen_open");
    fixture(&app);
    record(&app, "Task-1", LOCATION, TEXT);
    app.refused(
        &[
            "finding",
            "reopen",
            "--id",
            "Finding-1",
            "--reason",
            "Why",
            R,
            "Probe-1",
        ],
        409,
    );
    app.change(&["finding", "close", "--id", "Finding-1", "--reason", "Fixed"]);
    app.change(&[
        "finding",
        "reopen",
        "--id",
        "Finding-1",
        "--reason",
        "Regressed",
    ]);
    app.refused(
        &[
            "finding",
            "reopen",
            "--id",
            "Finding-1",
            "--reason",
            "Again",
            R,
            "Probe-1",
        ],
        409,
    );
}

#[test]
fn wfst_fr_00171_closed_finding_stays_in_state_file_and_report() {
    let app = App::new("closed_kept");
    fixture(&app);
    record(&app, "Task-1", LOCATION, TEXT);
    app.change(&[
        "finding",
        "close",
        "--id",
        "Finding-1",
        "--reason",
        "Fixed in Task-2",
    ]);
    let state = app.state_text();
    let line = state
        .lines()
        .find(|line| line.starts_with("finding\t"))
        .unwrap();
    assert!(
        line.contains("\tstatus=closed\treason=Fixed in Task-2\t"),
        "{line}"
    );
    let report_text = fs::read_to_string(app.report()).unwrap();
    assert!(
        report_text.contains("- Finding-1, closed: Fixed in Task-2, "),
        "{report_text}"
    );
}

// WFST-FR-00172: next work ignores findings.

#[test]
fn wfst_fr_00172_next_work_ignores_findings() {
    let app = App::new("next_ignores");
    fixture(&app);
    let before = app.ok(&["next"]);
    record(&app, "Task-1", LOCATION, TEXT);
    record(&app, "Story-1", "src/other.rs", TEXT);
    assert_eq!(app.ok(&["next"]), before);
    app.change(&["finding", "close", "--id", "Finding-1", "--reason", "Fixed"]);
    assert_eq!(app.ok(&["next"]), before);
    // A plan that is complete stays complete with an open finding.
    app.change(&["story", "retire", "--id", "Story-1"]);
    app.change(&["story", "retire", "--id", "Story-2"]);
    assert_eq!(app.ok(&["next"]), "Plan complete\n");
    record(&app, "Task-2", "src/late.rs", TEXT);
    assert_eq!(app.ok(&["next"]), "Plan complete\n");
}

// WFST-FR-00173: finding list.

#[test]
fn wfst_fr_00173_list_writes_every_finding_in_recorded_order() {
    let app = App::new("list");
    fixture(&app);
    assert_eq!(app.ok(&["finding", "list"]), "Findings: none\n");
    record(&app, "Task-2", "src/b.rs", "Second text");
    record(&app, "Task-1", "src/a.rs", "First text");
    record(&app, "Story-1", "src/c.rs", "Third text");
    app.change(&["finding", "close", "--id", "Finding-1", "--reason", "Fixed"]);
    app.change(&["finding", "close", "--id", "Finding-2", "--reason", "Fixed"]);
    app.change(&[
        "finding",
        "reopen",
        "--id",
        "Finding-2",
        "--reason",
        "Regressed",
    ]);
    assert_eq!(
        app.ok(&["finding", "list"]),
        format!(
            "Finding: Finding-1\tstatus: closed\titem: Task-2\tlocation: src/b.rs\tagent: tester\t\
             date: {TODAY}\ttext: Second text\treason: Fixed\n\
             Finding: Finding-2\tstatus: open\titem: Task-1\tlocation: src/a.rs\tagent: tester\t\
             date: {TODAY}\ttext: First text\treopened: Regressed\n\
             Finding: Finding-3\tstatus: open\titem: Story-1\tlocation: src/c.rs\tagent: tester\t\
             date: {TODAY}\ttext: Third text\n"
        )
    );
}

#[test]
fn wfst_fr_00173_list_escapes_free_text() {
    let app = App::new("list_escape");
    fixture(&app);
    record(&app, "Task-1", r"C:\src\a.rs", r"Path \n with backslash");
    let list = app.ok(&["finding", "list"]);
    assert!(list.contains(r"location: C:\\src\\a.rs"), "{list}");
    assert!(list.contains(r"text: Path \\n with backslash"), "{list}");
    assert_eq!(list.lines().count(), 1);
}

// WFST-FR-00178: open review findings of a task.

#[test]
fn wfst_fr_00178_task_show_labels_open_review_findings() {
    let app = App::new("review_label");
    fixture(&app);
    app.change(&[
        "task",
        "update",
        "--id",
        "Task-1",
        "--finding",
        "Reviewer finding one",
    ]);
    record(&app, "Task-1", LOCATION, TEXT);
    let shown = app.ok(&["task", "show", "--id", "Task-1"]);
    assert!(
        shown.contains("Open review finding: Reviewer finding one\n"),
        "{shown}"
    );
    assert!(!shown.contains("\nOpen finding:"), "{shown}");
    // Security findings are not mixed into the task.
    assert!(!shown.contains(TEXT), "{shown}");
}

/// Resolution of Change-request-4:
/// the task lines of the status report show each open review finding with its label.
#[test]
fn wfst_fr_00178_status_report_labels_open_review_findings() {
    let app = App::new("review_label_report");
    fixture(&app);
    app.change(&[
        "task",
        "update",
        "--id",
        "Task-1",
        "--finding",
        "Reviewer finding one",
    ]);
    let report_text = fs::read_to_string(app.report()).unwrap();
    let line = report_text
        .lines()
        .find(|line| line.starts_with("- Task-1: "))
        .unwrap();
    assert!(
        line.ends_with(", open review finding: Reviewer finding one"),
        "{line}"
    );
}

// WFST-AR-00116 and WFST-AR-00093: command sets.

#[test]
fn wfst_ar_00116_finding_find_and_list_do_not_change_the_state() {
    let app = App::new("read_commands");
    fixture(&app);
    record(&app, "Task-1", LOCATION, TEXT);
    let state = app.state_text();
    app.ok(&["finding", "find", "--location", LOCATION, "--text", TEXT]);
    app.ok(&["finding", "list"]);
    assert_eq!(app.state_text(), state);
    for args in [
        &["finding", "list", R, "Probe-1"][..],
        &[
            "finding",
            "find",
            "--location",
            LOCATION,
            "--text",
            TEXT,
            R,
            "Probe-1",
        ][..],
    ] {
        app.refused(args, 400);
    }
}

#[test]
fn wfst_ar_00093_finding_record_close_and_reopen_change_the_state() {
    let app = App::new("change_commands");
    fixture(&app);
    for args in [
        &[
            "finding",
            "record",
            "--agent",
            "tester",
            "--item",
            "Task-1",
            "--location",
            LOCATION,
            "--text",
            TEXT,
        ][..],
        &["finding", "close", "--id", "Finding-1", "--reason", "Fixed"][..],
        &[
            "finding",
            "reopen",
            "--id",
            "Finding-1",
            "--reason",
            "Regressed",
        ][..],
    ] {
        app.refused(args, 400);
        let state = app.state_text();
        app.change(args);
        assert_ne!(app.state_text(), state, "{args:?}");
        app.assert_report_current();
    }
    // Unknown and missing flags.
    for args in [
        &[
            "finding",
            "record",
            "--agent",
            "tester",
            "--item",
            "Task-1",
            "--location",
            LOCATION,
            R,
            "Probe-1",
        ][..],
        &["finding", "close", "--id", "Finding-1", R, "Probe-1"][..],
        &[
            "finding",
            "close",
            "--id",
            "Finding-1",
            "--reason",
            "Why",
            "--date",
            TODAY,
            R,
            "Probe-1",
        ][..],
        &["finding", "delete", "--id", "Finding-1", R, "Probe-1"][..],
    ] {
        app.refused(args, 400);
    }
}

// Request replays of finding commands, WFST-FR-00003 with WFST-FR-00165.

#[test]
fn wfst_fr_00003_wfst_fr_00165_repeated_record_replays_and_new_request_is_already_recorded() {
    let app = App::new("replay");
    fixture(&app);
    let args = [
        "finding",
        "record",
        "--agent",
        "tester",
        "--item",
        "Task-1",
        "--location",
        LOCATION,
        "--text",
        TEXT,
        R,
        "Request-1",
    ];
    let first = app.ok(&args);
    assert!(first.contains("recorded: new"));
    let state = app.state_text();
    assert_eq!(app.ok(&args), first);
    assert_eq!(app.state_text(), state);
    // The same finding under a new request ID is known, and gets the same ID.
    let mut again = args;
    again[11] = "Request-2";
    let second = app.ok(&again);
    assert!(
        second.starts_with("Finding: Finding-1\tstatus: open\trecorded: already recorded\t"),
        "{second}"
    );
    assert_eq!(app.plan().findings().len(), 1);
    // The first request ID cannot be reused for another finding.
    let mut other = args;
    other[7] = "src/other.rs";
    app.refused(&other, 409);
}

#[test]
fn wfst_fr_00003_repeated_close_replays_instead_of_conflict() {
    let app = App::new("replay_close");
    fixture(&app);
    record(&app, "Task-1", LOCATION, TEXT);
    let args = [
        "finding",
        "close",
        "--id",
        "Finding-1",
        "--reason",
        "Fixed",
        R,
        "Request-1",
    ];
    let first = app.ok(&args);
    assert_eq!(app.ok(&args), first);
    // A new request ID for the same close is a real second close.
    let mut again = args;
    again[7] = "Request-2";
    app.refused(&again, 409);
}

// WFST-AR-00085 and WFST-AR-00086: the status report.

#[test]
fn wfst_ar_00085_findings_come_last_in_recorded_order() {
    let app = App::new("report_order");
    fixture(&app);
    app.change(&[
        "answer",
        "record",
        "--item",
        "Task-1",
        "--agent",
        "orchestrator",
        "--question",
        "Q?",
        "--answer",
        "Record it for later.",
    ]);
    record(&app, "Task-2", "src/b.rs", "Second text");
    record(&app, "Task-1", "src/a.rs", "First text");
    let report_text = fs::read_to_string(app.report()).unwrap();
    let answers = report_text.find("## Answers").unwrap();
    let findings = report_text.find("## Security Findings").unwrap();
    assert!(answers < findings, "{report_text}");
    let section: Vec<&str> = report_text[findings..]
        .lines()
        .filter(|line| line.starts_with("- "))
        .collect();
    assert_eq!(section.len(), 2, "{section:?}");
    assert!(section[0].starts_with("- Finding-1, open, "), "{section:?}");
    assert!(
        section[0].ends_with("about Task-2 at src/b.rs: Second text"),
        "{section:?}"
    );
    assert!(section[1].starts_with("- Finding-2, open, "), "{section:?}");
    // The other parts keep their order before the findings.
    let order = [
        "## Next Work",
        "## Pending Questions",
        "## Increments",
        "## Stories",
        "## Tasks",
        "## Requirement Coverage",
        "## Answers",
        "## Security Findings",
    ];
    let positions: Vec<usize> = order
        .iter()
        .map(|part| report_text.find(part).unwrap())
        .collect();
    assert!(
        positions.windows(2).all(|pair| pair[0] < pair[1]),
        "{positions:?}"
    );
    assert_eq!(report_text, report::write(&app.plan()));
}

#[test]
fn wfst_ar_00085_report_without_findings_says_none() {
    let app = App::new("report_none");
    fixture(&app);
    let report_text = fs::read_to_string(app.report()).unwrap();
    let findings = report_text.find("## Security Findings").unwrap();
    assert_eq!(
        report_text[findings..].trim_end(),
        "## Security Findings\n\n- none"
    );
}

#[test]
fn wfst_ar_00086_finding_texts_are_escaped_in_the_report() {
    let app = App::new("report_escape");
    fixture(&app);
    let markup = r"<b>&amp; [x](http://example) `code` \ end";
    let escaped = r"&lt;b&gt;&amp;amp; \[x\](http://example) \`code\` \\ end";
    app.change(&[
        "finding",
        "record",
        "--agent",
        &format!("Agent {markup}"),
        "--item",
        "Task-1",
        "--location",
        &format!("Location {markup}"),
        "--text",
        &format!("Text {markup}"),
    ]);
    app.change(&[
        "finding",
        "close",
        "--id",
        "Finding-1",
        "--reason",
        &format!("Closed {markup}"),
    ]);
    let report_text = fs::read_to_string(app.report()).unwrap();
    assert!(
        report_text.contains(&format!(
            "- Finding-1, closed: Closed {escaped}, {TODAY}, Agent {escaped}, about Task-1 at \
             Location {escaped}: Text {escaped}\n"
        )),
        "{report_text}"
    );
    app.change(&[
        "finding",
        "reopen",
        "--id",
        "Finding-1",
        "--reason",
        &format!("Reopened {markup}"),
    ]);
    let report_text = fs::read_to_string(app.report()).unwrap();
    assert!(
        report_text.contains(&format!("- Finding-1, reopened: Reopened {escaped}, ")),
        "{report_text}"
    );
    assert!(!report_text.contains('<'), "{report_text}");
}

// WFST-AR-00087 and WFST-AR-00088: the state file.

#[test]
fn wfst_ar_00087_state_file_holds_findings_in_recorded_order() {
    let app = App::new("state_order");
    fixture(&app);
    record(&app, "Task-2", "src/b.rs", "Text, with comma");
    record(&app, "Task-1", "src/a.rs", TEXT);
    let state = app.state_text();
    let lines: Vec<&str> = state
        .lines()
        .filter(|line| line.starts_with("finding\t"))
        .collect();
    assert_eq!(lines.len(), 2);
    assert!(
        lines[0].starts_with("finding\tid=Finding-1\t")
            && lines[0].contains(r"text=Text\, with comma")
    );
    assert!(lines[1].starts_with("finding\tid=Finding-2\t"));
    // Findings come after answers and before the request log, DD-001.
    let kinds: Vec<&str> = state
        .lines()
        .skip(1)
        .map(|line| line.split('\t').next().unwrap())
        .collect();
    let first_finding = kinds.iter().position(|kind| *kind == "finding").unwrap();
    let last_answer = kinds.iter().rposition(|kind| *kind == "answer").unwrap();
    let first_request = kinds.iter().position(|kind| *kind == "request").unwrap();
    assert!(
        last_answer < first_finding && first_finding < first_request,
        "{kinds:?}"
    );
}

/// A state file with two findings, Finding-1 about Task-1 and Finding-2 about Story-2,
/// edited by `edit`, which gets the two finding lines; returns the 1-based line numbers.
fn edited_state(app: &App, edit: impl FnOnce(&mut String, &mut String)) -> (usize, usize) {
    record(app, "Task-1", "src/a.rs", "First text");
    record(app, "Story-2", "src/b.rs", "Second text");
    let mut lines: Vec<String> = app.state_text().lines().map(str::to_owned).collect();
    let first = lines
        .iter()
        .position(|line| line.starts_with("finding\t"))
        .unwrap();
    let (head, tail) = lines.split_at_mut(first + 1);
    edit(&mut head[first], &mut tail[0]);
    let text: String = lines.iter().map(|line| format!("{line}\n")).collect();
    fs::write(app.state(), text).unwrap();
    (first + 1, first + 2)
}

fn set(line: &mut String, key: &str, value: &str) {
    let prefix = format!("{key}=");
    let parts: Vec<String> = line
        .split('\t')
        .map(|part| {
            if part.starts_with(&prefix) {
                format!("{key}={value}")
            } else {
                part.to_owned()
            }
        })
        .collect();
    let changed = parts.join("\t");
    assert_ne!(&changed, line, "no field {key}");
    *line = changed;
}

/// Asserts that every command is refused with 422 and the line number.
fn assert_state_refused(app: &App, line: usize) {
    for args in [
        &["next"][..],
        &["finding", "list"][..],
        &[
            "story",
            "add",
            "--id",
            "Story-9",
            "--increment",
            "Inc-1",
            R,
            "Probe-1",
        ][..],
    ] {
        let outcome = app.refused(args, 422);
        assert!(
            outcome.stderr.contains(&format!("line {line}")),
            "{args:?}: {}",
            outcome.stderr
        );
    }
}

#[test]
fn wfst_ar_00088_malformed_finding_id_is_refused() {
    for (index, bad) in [
        "Finding-01",
        "Finding-+1",
        "Finding-x",
        "Finding-",
        "Bug-1",
        "finding-1",
    ]
    .iter()
    .enumerate()
    {
        let app = App::new(&format!("state_bad_id_{index}"));
        fixture(&app);
        let (first, _) = edited_state(&app, |first, _| set(first, "id", bad));
        assert_state_refused(&app, first);
    }
}

#[test]
fn wfst_ar_00088_finding_id_twice_is_refused() {
    let app = App::new("state_id_twice");
    fixture(&app);
    let (_, second) = edited_state(&app, |_, second| set(second, "id", "Finding-1"));
    assert_state_refused(&app, second);
}

#[test]
fn wfst_ar_00088_item_that_is_not_a_task_or_story_is_refused() {
    for (index, item) in ["Req-1", "plan", "Task-9", "Story-9"].iter().enumerate() {
        let app = App::new(&format!("state_item_{index}"));
        fixture(&app);
        let (first, _) = edited_state(&app, |first, _| set(first, "item", item));
        assert_state_refused(&app, first);
    }
}

#[test]
fn wfst_ar_00088_closed_finding_without_reason_is_refused() {
    let app = App::new("state_closed_no_reason");
    fixture(&app);
    let (first, _) = edited_state(&app, |first, _| set(first, "status", "closed"));
    assert_state_refused(&app, first);
}

#[test]
fn wfst_ar_00088_open_finding_with_close_reason_is_refused() {
    let app = App::new("state_open_with_reason");
    fixture(&app);
    let (first, _) = edited_state(&app, |first, _| set(first, "reason", "Fixed"));
    assert_state_refused(&app, first);
}

#[test]
fn wfst_ar_00088_closed_finding_with_reopen_reason_is_refused() {
    let app = App::new("state_closed_reopened");
    fixture(&app);
    let (first, _) = edited_state(&app, |first, _| {
        set(first, "status", "closed");
        set(first, "reason", "Fixed");
        set(first, "reopened", "Regressed");
    });
    assert_state_refused(&app, first);
}

#[test]
fn wfst_ar_00088_same_location_and_text_twice_is_refused() {
    let app = App::new("state_same_finding");
    fixture(&app);
    let (_, second) = edited_state(&app, |_, second| {
        set(second, "location", "src/a.rs");
        set(second, "text", "First text");
    });
    assert_state_refused(&app, second);
}

#[test]
fn wfst_ar_00088_valid_finding_records_are_accepted() {
    let app = App::new("state_valid");
    fixture(&app);
    // An open finding with a reopen reason, and a closed finding, both edited by hand.
    edited_state(&app, |first, second| {
        set(first, "reopened", "Regressed");
        set(second, "status", "closed");
        set(second, "reason", "Fixed");
    });
    let list = app.ok(&["finding", "list"]);
    assert!(
        list.contains("reopened: Regressed") && list.contains("reason: Fixed"),
        "{list}"
    );
}

/// Finding IDs out of sequence, for example Finding-1 then Finding-3.
#[test]
fn wfst_ar_00088_finding_ids_out_of_sequence_are_refused() {
    let app = App::new("state_sequence");
    fixture(&app);
    let (_, second) = edited_state(&app, |_, second| set(second, "id", "Finding-3"));
    assert_state_refused(&app, second);
}

#[test]
fn wfst_ar_00086_open_review_findings_are_escaped_on_task_lines() {
    let app = App::new("report_escape_review");
    fixture(&app);
    let markup = "<b>&amp; [x](http://example) `code` \\ <!-- hidden --> end";
    let escaped = r"&lt;b&gt;&amp;amp; \[x\](http://example) \`code\` \\ &lt;!-- hidden --&gt; end";
    app.change(&["task", "update", "--id", "Task-1", "--finding", markup]);
    let report_text = fs::read_to_string(app.report()).unwrap();
    let line = report_text
        .lines()
        .find(|line| line.starts_with("- Task-1: "))
        .unwrap();
    let (_, after) = line
        .split_once(", open review finding: ")
        .unwrap_or_else(|| panic!("no open review finding on the task line: {line}"));
    assert_eq!(after, escaped);
    assert!(!report_text.contains('<'), "{report_text}");
}
