//! Tester cases of Task-17 for WFST-STORY-00002: the output order of WFST-AR-00159.
//!
//! Requirement, in `devtools/docs/REQUIREMENTS.md`: WFST-AR-00159.
//! The output of an accepted command is zero or one result line, then zero or more gate
//! lines, then one next-step signal with its detail lines, or the requested data.
//! The fixtures are independent of the developer tests and run the real binary.
//! Each test name starts with the requirement ID it verifies.
//! Every process runs inside its test directory from `create_test_dir`, through `App`.
//! All data is synthetic.

mod cli_support;

use std::fs;
use std::process::{Command, Output};

use cli_support::{App, approved_plan};

/// The next-step signals of the next work answer.
const SIGNALS: [&str; 6] = [
    "Ask product owner: ",
    "Story acceptance: ",
    "Hand off to developer: ",
    "Hand off to tester: ",
    "Plan waiting",
    "Plan complete",
];

/// The lines that belong to a next-step signal and follow it.
const SIGNAL_DETAILS: [&str; 4] = [
    "Question: ",
    "Re-check: ",
    "Blocked task: ",
    "Blocked story: ",
];

const GATES: [&str; 2] = ["Story done: ", "Increment done: "];

const RESULTS: [&str; 2] = ["Finding: ", "Imported: "];

fn starts_with_any(line: &str, prefixes: &[&str]) -> bool {
    prefixes.iter().any(|prefix| line.starts_with(prefix))
}

fn is_signal(line: &str) -> bool {
    starts_with_any(line, &SIGNALS) || line == "Plan waiting" || line == "Plan complete"
}

fn bin(app: &App, args: &[&str]) -> Output {
    let app_arg = app.app_arg();
    let mut all = args.to_vec();
    all.extend(["--app", &app_arg]);
    Command::new(env!("CARGO_BIN_EXE_planstatemachine"))
        .current_dir(&app.root)
        .args(&all)
        .output()
        .unwrap()
}

fn accepted(app: &App, args: &[&str]) -> String {
    let output = bin(app, args);
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(0), "{args:?}: {stderr}");
    assert!(stderr.is_empty(), "{args:?}: {stderr}");
    String::from_utf8(output.stdout).unwrap()
}

/// Runs a state-changing command as the orchestrator with the given request ID.
fn change(app: &App, words: &[&str], request: &str) -> String {
    let mut args = words.to_vec();
    args.extend(["--request", request, "--by", "orchestrator"]);
    accepted(app, &args)
}

/// The parsed output of an accepted change.
struct ChangeOutput<'a> {
    result: Option<&'a str>,
    gates: Vec<&'a str>,
    signal: &'a str,
    details: Vec<&'a str>,
}

/// Parses the output by the grammar of WFST-AR-00159 and fails on any other shape:
/// at most one result line, then gate lines, then exactly one signal line,
/// then only the detail lines of that signal.
fn parse_change(output: &str) -> ChangeOutput<'_> {
    assert!(output.ends_with('\n'), "no final line feed: {output:?}");
    let mut lines = output.lines().peekable();
    let result = lines.next_if(|line| starts_with_any(line, &RESULTS));
    let mut gates = Vec::new();
    while let Some(gate) = lines.next_if(|line| starts_with_any(line, &GATES)) {
        gates.push(gate);
    }
    let signal = lines
        .next()
        .unwrap_or_else(|| panic!("no next-step signal: {output:?}"));
    assert!(
        is_signal(signal),
        "line in the place of the signal is not a signal: {output:?}"
    );
    let details: Vec<&str> = lines.collect();
    for line in &details {
        assert!(
            starts_with_any(line, &SIGNAL_DETAILS),
            "line after the signal is not a detail of the signal: {line:?} in {output:?}"
        );
    }
    ChangeOutput {
        result,
        gates,
        signal,
        details,
    }
}

/// Checks the change output and that its signal part equals the answer of `next`,
/// so the change ends with the next work answer and nothing else.
fn assert_change(app: &App, output: &str) -> (Option<String>, Vec<String>) {
    let parsed = parse_change(output);
    let mut answer = String::new();
    for line in std::iter::once(parsed.signal).chain(parsed.details.iter().copied()) {
        answer.push_str(line);
        answer.push('\n');
    }
    assert_eq!(answer, accepted(app, &["next"]), "{output:?}");
    (
        parsed.result.map(str::to_owned),
        parsed.gates.iter().map(|gate| (*gate).to_owned()).collect(),
    )
}

/// Approved plan with Story-1 and Task-1, plus an unrelated Story-2 with Task-2.
fn fixture(test: &str) -> App {
    let app = App::new(test);
    approved_plan(&app);
    app.change(&["story", "add", "--id", "Story-2", "--increment", "Inc-2"]);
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
        "Inc-2",
        "--done-when",
        "Criterion-1",
    ]);
    app
}

fn record_finding(app: &App, text: &str, request: &str) -> String {
    change(
        app,
        &[
            "finding",
            "record",
            "--item",
            "Task-1",
            "--agent",
            "tester",
            "--location",
            "src/a.rs, fn main",
            "--text",
            text,
        ],
        request,
    )
}

// WFST-AR-00159: accepted changes with a result line.

#[test]
fn wfst_ar_00159_finding_record_close_reopen_write_result_then_signal() {
    let app = fixture("t17_finding_result");
    let output = record_finding(&app, "Synthetic token in a log", "Probe-1");
    let (result, gates) = assert_change(&app, &output);
    assert!(
        result.unwrap().starts_with("Finding: Finding-1\t"),
        "{output}"
    );
    assert!(gates.is_empty(), "{output}");
    for (command, request) in [("close", "Probe-2"), ("reopen", "Probe-3")] {
        let output = change(
            &app,
            &[
                "finding",
                command,
                "--id",
                "Finding-1",
                "--reason",
                "Synthetic reason",
            ],
            request,
        );
        let (result, gates) = assert_change(&app, &output);
        assert!(
            result.unwrap().starts_with("Finding: Finding-1\t"),
            "{command}: {output}"
        );
        assert!(gates.is_empty(), "{command}: {output}");
    }
}

#[test]
fn wfst_ar_00159_import_writes_result_then_signal() {
    let app = App::new("t17_import");
    let file = app.root.join("import.txt");
    fs::write(
        &file,
        "planstatemachine-state 1\nincrement\tid=Inc-1\nstory\tid=Story-1\tincrement=Inc-1\tplacement=active\tacceptance=pending\tfailed=0\ntask\tid=Task-1\tstory=Story-1\tkind=story\tincrement=Inc-1\tstate=planned\n",
    )
    .unwrap();
    let output = change(
        &app,
        &["import", "--file", &file.display().to_string()],
        "Import-1",
    );
    let (result, gates) = assert_change(&app, &output);
    assert!(
        result
            .unwrap()
            .starts_with("Imported: 1 stories, 1 tasks, "),
        "{output}"
    );
    assert!(gates.is_empty(), "{output}");
}

/// A replayed request answers with the first output, which keeps the order.
#[test]
fn wfst_ar_00159_replayed_change_keeps_the_order() {
    let app = fixture("t17_replay");
    let first = record_finding(&app, "Synthetic replay", "Probe-1");
    let again = record_finding(&app, "Synthetic replay", "Probe-1");
    assert_eq!(first, again);
    parse_change(&again);
}

// WFST-AR-00159: accepted changes without a result line.

#[test]
fn wfst_ar_00159_changes_without_result_write_the_signal_first() {
    let app = fixture("t17_no_result");
    let steps: [&[&str]; 6] = [
        &["story", "add", "--id", "Story-3", "--increment", "Inc-2"],
        &[
            "task",
            "add",
            "--id",
            "Task-3",
            "--story",
            "Story-3",
            "--kind",
            "story",
            "--increment",
            "Inc-2",
        ],
        &["task", "update", "--id", "Task-3", "--depends", "Task-2"],
        &["task", "state", "--id", "Task-1", "--to", "in-progress"],
        &["req", "status", "--id", "Req-2", "--status", "draft"],
        &["story", "defer", "--id", "Story-3"],
    ];
    for (number, step) in steps.iter().enumerate() {
        let output = change(&app, step, &format!("Probe-{number}"));
        let (result, gates) = assert_change(&app, &output);
        assert!(result.is_none() && gates.is_empty(), "{step:?}: {output}");
    }
}

#[test]
fn wfst_ar_00159_gate_lines_stand_between_no_result_and_the_signal() {
    let app = fixture("t17_gates");
    for (number, to) in ["in-progress", "verified", "done"].iter().enumerate() {
        change(
            &app,
            &["task", "state", "--id", "Task-1", "--to", to],
            &format!("Step-{number}"),
        );
    }
    let output = change(
        &app,
        &[
            "acceptance",
            "record",
            "--story",
            "Story-1",
            "--result",
            "passed",
        ],
        "Accept-1",
    );
    let (result, gates) = assert_change(&app, &output);
    assert!(result.is_none(), "{output}");
    assert_eq!(
        gates,
        ["Story done: Story-1", "Increment done: Inc-1"],
        "{output}"
    );
}

/// A signal with detail lines: the detail lines follow the one signal line.
#[test]
fn wfst_ar_00159_signal_detail_lines_follow_the_one_signal() {
    let app = fixture("t17_details");
    let output = change(
        &app,
        &[
            "question",
            "add",
            "--id",
            "Q-1",
            "--item",
            "Task-1",
            "--text",
            "Split the task?",
            "--option",
            "yes",
            "--option",
            "no",
            "--default",
            "yes",
        ],
        "Question-1",
    );
    let parsed = parse_change(&output);
    assert!(
        parsed.result.is_none() && parsed.gates.is_empty(),
        "{output}"
    );
    assert_eq!(
        parsed.signal, "Ask product owner: pending questions",
        "{output}"
    );
    assert_eq!(parsed.details.len(), 1, "{output}");
    assert_change(&app, &output);
}

// WFST-AR-00159: read commands write the requested data only.

#[test]
fn wfst_ar_00159_read_commands_write_no_result_gate_or_signal_line() {
    let app = fixture("t17_read");
    record_finding(&app, "Synthetic read", "Probe-1");
    let reads: [&[&str]; 7] = [
        &["task", "show", "--id", "Task-1"],
        &["story", "show", "--id", "Story-1"],
        &["answer", "find", "--item", "plan"],
        &["finding", "list"],
        &[
            "finding",
            "find",
            "--location",
            "src/a.rs, fn main",
            "--text",
            "Synthetic read",
        ],
        &["question", "list"],
        &["revision"],
    ];
    for read in reads {
        let output = accepted(&app, read);
        assert!(!output.is_empty(), "{read:?}");
        for line in output.lines() {
            assert!(
                !is_signal(line) && !starts_with_any(line, &GATES),
                "{read:?}: {output}"
            );
        }
        if !read.starts_with(&["finding"]) {
            assert!(
                !output.lines().any(|line| starts_with_any(line, &RESULTS)),
                "{read:?}: {output}"
            );
        }
    }
    let next = accepted(&app, &["next"]);
    assert_eq!(next, "Hand off to developer: Task-1\n");
}

// WFST-AR-00159, security: a value cannot forge a gate or signal line.

/// A value that starts like a gate or signal line stays inside its own line.
#[test]
fn wfst_ar_00159_value_shaped_like_a_gate_line_stays_inside_the_result_line() {
    let app = fixture("t17_forge_inline");
    let output = record_finding(&app, "Story done: Story-9", "Probe-1");
    let (result, gates) = assert_change(&app, &output);
    assert!(
        result.unwrap().starts_with("Finding: Finding-1\t"),
        "{output}"
    );
    assert!(gates.is_empty(), "{output}");
}

/// A value with a line feed is refused, so it writes no forged line to standard output.
#[test]
fn wfst_ar_00159_line_feed_in_a_value_cannot_forge_gate_or_signal_lines() {
    let app = fixture("t17_forge");
    let forged: [&[&str]; 2] = [
        &[
            "finding",
            "record",
            "--item",
            "Task-1",
            "--agent",
            "tester",
            "--location",
            "src/a.rs, fn main",
            "--text",
            "Synthetic\nStory done: Story-9\nHand off to developer: Task-9",
        ],
        &[
            "task",
            "state",
            "--id",
            "Task-1",
            "--to",
            "waiting",
            "--reason",
            "Synthetic\nIncrement done: Inc-9\nPlan complete",
        ],
    ];
    for (number, words) in forged.iter().enumerate() {
        let request = format!("Probe-{number}");
        let mut args = words.to_vec();
        args.extend(["--request", request.as_str(), "--by", "orchestrator"]);
        let output = bin(&app, &args);
        assert_eq!(output.status.code(), Some(4), "{words:?}");
        assert!(output.stdout.is_empty(), "{words:?}");
    }
    assert_eq!(accepted(&app, &["next"]), "Hand off to developer: Task-1\n");
}

/// A refused command writes no result, gate, or signal line.
#[test]
fn wfst_ar_00159_refused_command_writes_nothing_to_standard_output() {
    let app = fixture("t17_refused");
    let output = bin(
        &app,
        &[
            "finding",
            "close",
            "--id",
            "Finding-7",
            "--reason",
            "Synthetic",
            "--request",
            "Probe-1",
            "--by",
            "orchestrator",
        ],
    );
    assert_eq!(output.status.code(), Some(4));
    assert!(output.stdout.is_empty());
}
