//! Story acceptance cases for WFST-STORY-00001: the state file across real processes.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`:
//! WFST-AR-00011 to WFST-AR-00013, WFST-AR-00016, WFST-AR-00018, WFST-AR-00019, WFST-AR-00023,
//! WFST-AR-00044, WFST-AR-00069, WFST-FR-00200, WFST-FR-00201, and WFST-FR-00204,
//! with WFST-STORY-00001-Criterion-1 to Criterion-6 in `devtools/docs/USER_STORIES.md`.
//! The task tests check each rule on its own; these cases cross the tasks of the story:
//! the requirement status rules of Task-1 and the recorded IDs of Task-2 against the
//! state file rules of Task-3, each command in a new process of the `planstatemachine` binary.
//! Each test name starts with the criterion it verifies.
//! All data is synthetic.

mod cli_support;

use std::cell::Cell;
use std::collections::BTreeSet;
use std::fs;
use std::process::{Command, Output};
use std::sync::{Arc, Mutex};
use std::thread;

use cli_support::{App, tree};

fn binary(app: &App, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_planstatemachine"))
        .args(args)
        .args(["--app", &app.app_arg()])
        .output()
        .unwrap()
}

/// Sends commands to new processes of the binary, each change with a new request ID.
struct Session<'a> {
    app: &'a App,
    requests: Cell<u32>,
}

impl<'a> Session<'a> {
    fn new(app: &'a App) -> Self {
        Self {
            app,
            requests: Cell::new(0),
        }
    }

    fn read(&self, args: &[&str]) -> String {
        let output = binary(self.app, args);
        assert_eq!(
            output.status.code(),
            Some(0),
            "{args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap()
    }

    /// Runs a change as `by`; the change must be accepted.
    fn change(&self, by: &str, args: &[&str]) -> String {
        let next = self.requests.get() + 1;
        self.requests.set(next);
        let request = format!("Story1-{next}");
        let mut all = args.to_vec();
        all.extend(["--by", by, "--request", request.as_str()]);
        self.read(&all)
    }

    /// Runs a command that must be refused with exit status 4 and an HTTP-style status line,
    /// and checks that the state file, the status report, and the `docs` tree stay unchanged.
    fn refused(&self, args: &[&str]) -> String {
        let state = fs::read(self.app.state()).ok();
        let report = fs::read(self.app.report()).ok();
        let files = tree(&self.app.docs());
        let output = binary(self.app, args);
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        assert_eq!(output.status.code(), Some(4), "{args:?}: {stderr}");
        assert!(output.stdout.is_empty(), "{args:?}: output on refusal");
        assert!(
            ["400 ", "403 ", "404 ", "409 ", "422 "]
                .iter()
                .any(|status| stderr.starts_with(status)),
            "{args:?}: {stderr}"
        );
        assert_eq!(
            fs::read(self.app.state()).ok(),
            state,
            "{args:?}: state changed"
        );
        assert_eq!(
            fs::read(self.app.report()).ok(),
            report,
            "{args:?}: report changed"
        );
        assert_eq!(tree(&self.app.docs()), files, "{args:?}: files changed");
        stderr
    }
}

/// A plan with every kind of item: requirements in each status of WFST-FR-00204,
/// active and deferred stories, tasks, a pending question, an answer, and a finding.
fn populated(session: &Session) {
    for (id, path) in [
        ("Req-1", &["draft", "approved"][..]),
        ("Req-2", &["draft", "approved"][..]),
        ("Req-3", &["draft", "retired"][..]),
        ("Req-4", &["draft", "approved", "draft"][..]),
    ] {
        for status in path {
            session.change(
                "architect",
                &["req", "status", "--id", id, "--status", status],
            );
        }
    }
    session.change(
        "architect",
        &[
            "req",
            "status",
            "--id",
            "Req-2",
            "--status",
            "superseded",
            "--replaced-by",
            "Req-1",
        ],
    );
    session.change(
        "planner",
        &["story", "add", "--id", "Story-1", "--increment", "Inc-1"],
    );
    session.change(
        "planner",
        &["story", "add", "--id", "Story-2", "--increment", "Inc-2"],
    );
    session.change(
        "planner",
        &["story", "add", "--id", "Story-3", "--increment", "Inc-2"],
    );
    session.change("planner", &["story", "defer", "--id", "Story-3"]);
    session.change(
        "planner",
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
            "Story-1-Criterion-1",
            "--covers",
            "Req-1",
        ],
    );
    session.change(
        "planner",
        &[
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
            "--depends",
            "Task-1",
        ],
    );
    session.change(
        "orchestrator",
        &[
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
        ],
    );
    session.change(
        "orchestrator",
        &["task", "state", "--id", "Task-1", "--to", "in-progress"],
    );
    session.change(
        "planner",
        &[
            "question",
            "add",
            "--id",
            "Q-1",
            "--item",
            "Task-2",
            "--text",
            "Split the task?",
            "--option",
            "yes",
            "--option",
            "no",
            "--default",
            "no",
        ],
    );
    session.change(
        "orchestrator",
        &[
            "finding",
            "record",
            "--agent",
            "tester",
            "--item",
            "Task-1",
            "--location",
            "src/load.rs, fn load",
            "--text",
            "Synthetic finding.",
        ],
    );
}

/// The read-only commands of the tool, as an agent sends them.
const READS: [&[&str]; 11] = [
    &["next"],
    &["revision"],
    &["report"],
    &["task", "show", "--id", "Task-1"],
    &["task", "show", "--id", "Task-2"],
    &["story", "show", "--id", "Story-1"],
    &["story", "show", "--id", "Story-3"],
    &["answer", "find", "--item", "plan"],
    &["question", "list"],
    &["finding", "list"],
    &[
        "finding",
        "find",
        "--location",
        "src/load.rs, fn load",
        "--text",
        "Synthetic finding.",
    ],
];

/// WFST-STORY-00001-Criterion-1 with WFST-FR-00204 and WFST-FR-00202:
/// after requirement status changes of every allowed kind and refused ones,
/// new processes read every item, answer, and pending question back unchanged,
/// and reading never changes the state file.
#[test]
fn wfst_story_00001_criterion_1_every_read_is_unchanged_across_restarts() {
    let app = App::new("story1_restart");
    let session = Session::new(&app);
    populated(&session);
    let state = fs::read(app.state()).unwrap();
    let first: Vec<String> = READS.iter().map(|args| session.read(args)).collect();
    // The read-back holds the values the caller entered.
    assert!(first[3].contains("State: in-progress"), "{}", first[3]);
    assert!(first[3].contains("Covers: Req-1"), "{}", first[3]);
    assert!(
        first[3].contains("Done when: Story-1-Criterion-1"),
        "{}",
        first[3]
    );
    assert!(first[8].contains("Question: Q-1\titem: Task-2\ttext: Split the task?"));
    assert!(first[7].contains("Yes."), "{}", first[7]);
    assert!(first[9].contains("Finding: Finding-1\tstatus: open\titem: Task-1"));
    let text = String::from_utf8(state.clone()).unwrap();
    for line in [
        "requirement\tid=Req-1\tstatus=approved\treplaced-by=\n",
        "requirement\tid=Req-2\tstatus=superseded\treplaced-by=Req-1\n",
        "requirement\tid=Req-3\tstatus=retired\treplaced-by=\n",
        "requirement\tid=Req-4\tstatus=draft\treplaced-by=\n",
    ] {
        assert!(text.contains(line), "{line:?} missing");
    }
    // Refused status changes of WFST-FR-00204 between the restarts change nothing.
    for (id, status) in [
        ("Req-3", "approved"),
        ("Req-2", "draft"),
        ("Req-2", "approved"),
        ("Req-4", "superseded"),
        ("Req-9", "approved"),
    ] {
        session.refused(&[
            "req",
            "status",
            "--id",
            id,
            "--status",
            status,
            "--by",
            "architect",
            "--request",
            "Refused-1",
        ]);
    }
    for _ in 0..2 {
        let again: Vec<String> = READS.iter().map(|args| session.read(args)).collect();
        assert_eq!(again, first);
        assert_eq!(fs::read(app.state()).unwrap(), state);
    }
}

/// WFST-STORY-00001-Criterion-2 and WFST-AR-00012:
/// while separate processes write, a reader sees only a complete state file
/// that some command left behind, never a partial one.
#[test]
fn wfst_story_00001_criterion_2_reader_sees_only_complete_states_of_writing_processes() {
    let app = App::new("story1_reader");
    let session = Session::new(&app);
    session.change(
        "planner",
        &["story", "add", "--id", "Story-0", "--increment", "Inc-1"],
    );
    let complete = Arc::new(Mutex::new(vec![fs::read(app.state()).unwrap()]));
    let writer = {
        let (app_arg, state) = (app.app_arg(), app.state());
        let complete = Arc::clone(&complete);
        thread::spawn(move || {
            // Text near the 2000-character limit of WFST-AR-00034 makes each write span several blocks.
            let text = "Synthetic question text. ".repeat(79);
            for number in 1..=40 {
                let story = format!("Story-{number}");
                let question = format!("Q-{number}");
                let commands: [Vec<&str>; 2] = [
                    vec!["story", "add", "--id", &story, "--increment", "Inc-1"],
                    vec![
                        "question",
                        "add",
                        "--id",
                        &question,
                        "--item",
                        &story,
                        "--text",
                        &text,
                        "--option",
                        "yes",
                        "--default",
                        "yes",
                    ],
                ];
                for (index, command) in commands.iter().enumerate() {
                    let request = format!("Write-{number}-{index}");
                    let output = Command::new(env!("CARGO_BIN_EXE_planstatemachine"))
                        .args(command)
                        .args(["--by", "planner", "--request", &request, "--app", &app_arg])
                        .output()
                        .unwrap();
                    assert_eq!(
                        output.status.code(),
                        Some(0),
                        "{}",
                        String::from_utf8_lossy(&output.stderr)
                    );
                    // No other process writes, so the file now holds the complete new state.
                    complete.lock().unwrap().push(fs::read(&state).unwrap());
                }
            }
        })
    };
    let mut seen = BTreeSet::new();
    while !writer.is_finished() {
        seen.insert(fs::read(app.state()).expect("the state file vanished during a write"));
    }
    writer.join().unwrap();
    let complete = complete.lock().unwrap();
    assert_eq!(complete.len(), 81);
    for snapshot in &seen {
        assert!(
            complete.contains(snapshot),
            "reader saw a state file that no command left behind, {} bytes",
            snapshot.len()
        );
    }
    assert!(seen.len() > 1, "the reader saw no write");
}

/// WFST-STORY-00001-Criterion-3 with WFST-AR-00013, WFST-FR-00200, WFST-FR-00201, and
/// WFST-FR-00204: each kind of refused command leaves the state file, the status report,
/// and the `docs` directory unchanged, and leaves no temporary file behind.
#[test]
fn wfst_story_00001_criterion_3_every_kind_of_refusal_changes_nothing() {
    let app = App::new("story1_refused");
    let session = Session::new(&app);
    populated(&session);
    let revision = session.read(&["revision"]);
    let by = |args: &[&'static str], who: &'static str, request: &'static str| {
        let mut all = args.to_vec();
        all.extend(["--by", who, "--request", request]);
        all
    };
    let refusals: Vec<Vec<&str>> = vec![
        // State machine refusals.
        by(
            &["task", "state", "--id", "Task-2", "--to", "done"],
            "orchestrator",
            "New-1",
        ),
        by(
            &["req", "status", "--id", "Req-3", "--status", "approved"],
            "architect",
            "New-2",
        ),
        by(
            &["req", "status", "--id", "Req-2", "--status", "retired"],
            "architect",
            "New-3",
        ),
        by(
            &["req", "status", "--id", "Req-5", "--status", "approved"],
            "architect",
            "New-4",
        ),
        by(
            &[
                "req",
                "status",
                "--id",
                "Req-4",
                "--status",
                "retired",
                "--replaced-by",
                "Req-1",
            ],
            "architect",
            "New-5",
        ),
        by(
            &[
                "acceptance",
                "record",
                "--story",
                "Story-1",
                "--result",
                "passed",
            ],
            "orchestrator",
            "New-6",
        ),
        by(
            &[
                "story",
                "bring-back",
                "--id",
                "Story-1",
                "--increment",
                "Inc-1",
            ],
            "planner",
            "New-7",
        ),
        // Duplicate and cross-kind IDs.
        by(
            &["story", "add", "--id", "Story-1", "--increment", "Inc-1"],
            "planner",
            "New-8",
        ),
        by(
            &["story", "add", "--id", "Task-1", "--increment", "Inc-1"],
            "planner",
            "New-9",
        ),
        by(
            &[
                "task",
                "add",
                "--id",
                "Req-1",
                "--story",
                "Story-1",
                "--kind",
                "story",
                "--increment",
                "Inc-1",
            ],
            "planner",
            "New-10",
        ),
        by(
            &["req", "status", "--id", "Story-2", "--status", "draft"],
            "architect",
            "New-11",
        ),
        by(
            &[
                "question",
                "add",
                "--id",
                "Q-1",
                "--item",
                "Task-1",
                "--text",
                "Again?",
                "--default",
                "no",
            ],
            "planner",
            "New-12",
        ),
        // A request ID reused for a different command.
        by(
            &["story", "add", "--id", "Story-9", "--increment", "Inc-1"],
            "planner",
            "Story1-1",
        ),
        // Wrong caller, malformed input, and injection attempts.
        by(
            &["story", "add", "--id", "Story-9", "--increment", "Inc-1"],
            "developer",
            "New-13",
        ),
        by(
            &["story", "add", "--id", "../Story-9", "--increment", "Inc-1"],
            "planner",
            "New-14",
        ),
        by(
            &["story", "add", "--id", "Story-9;rm", "--increment", "Inc-1"],
            "planner",
            "New-15",
        ),
        by(
            &[
                "story",
                "add",
                "--id",
                "Story-9",
                "--increment",
                "Inc-1",
                "--bogus",
                "x",
            ],
            "planner",
            "New-16",
        ),
        by(
            &["task", "update", "--id", "Task-1", "--changed-file", "a.rs"],
            "planner",
            "New-17",
        ),
        by(
            &["finding", "close", "--id", "Finding-9", "--reason", "x"],
            "orchestrator",
            "New-18",
        ),
        vec![
            "story",
            "add",
            "--id",
            "Story-9",
            "--increment",
            "Inc-1",
            "--by",
            "planner",
        ],
        vec!["next", "--request", "New-19"],
        vec!["task", "show", "--id", "Task-9"],
    ];
    for args in &refusals {
        session.refused(args);
    }
    // WFST-FR-00201: the cross-kind refusal names the kind and the ID already in use.
    let message = session.refused(&refusals[8]);
    assert!(
        message.contains("task") && message.contains("Task-1"),
        "{message}"
    );
    assert_eq!(session.read(&["revision"]), revision);
    assert_eq!(tree(&app.docs()), ["PLAN_STATE.txt", "PLAN_STATUS.md"]);
}

/// WFST-STORY-00001-Criterion-4 with WFST-AR-00016 and WFST-AR-00018:
/// without a state file, every read-only command in a new process reads an empty plan
/// and creates no file; the first refused change creates nothing either.
#[test]
fn wfst_story_00001_criterion_4_processes_read_an_empty_plan_and_create_nothing() {
    let app = App::new("story1_empty");
    let session = Session::new(&app);
    assert_eq!(session.read(&["revision"]), "Revision: 0\n");
    for args in [
        &["next"][..],
        &["report"],
        &["question", "list"],
        &["finding", "list"],
        &["answer", "find", "--item", "Task-1"],
        &["finding", "find", "--location", "a.rs, fn b", "--text", "x"],
    ] {
        session.read(args);
    }
    for args in [
        &["task", "show", "--id", "Task-1"][..],
        &["story", "show", "--id", "Story-1"],
    ] {
        session.refused(args);
    }
    session.refused(&[
        "task",
        "state",
        "--id",
        "Task-1",
        "--to",
        "in-progress",
        "--by",
        "orchestrator",
        "--request",
        "Empty-1",
    ]);
    assert_eq!(app.tree(), vec!["app", "app/docs"]);
}

/// Splits each line of a state file into its record type and its first field,
/// the key of the item the line holds.
fn item_keys(lines: &[&str]) -> Vec<String> {
    lines
        .iter()
        .map(|line| line.split('\t').take(2).collect::<Vec<_>>().join("\t"))
        .collect()
}

/// The keys of the lines only in `before` and of the lines only in `after`;
/// the lines both hold must keep their order.
fn changed_items(before: &str, after: &str) -> (Vec<String>, Vec<String>) {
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
    let kept = |lines: &[&str], drop: &[&str]| -> Vec<String> {
        lines
            .iter()
            .filter(|line| !drop.contains(line))
            .map(|line| line.to_string())
            .collect()
    };
    assert_eq!(
        kept(&before, &removed),
        kept(&after, &added),
        "unchanged lines moved"
    );
    (item_keys(&removed), item_keys(&added))
}

/// WFST-STORY-00001-Criterion-5 and WFST-AR-00011, for the command kinds that the
/// task tests leave out: a line-based diff shows exactly the changed items, each on its own
/// line, plus one request line, also for text with line feeds.
#[test]
fn wfst_story_00001_criterion_5_diff_of_every_command_kind_shows_only_changed_items() {
    let app = App::new("story1_diff");
    let session = Session::new(&app);
    populated(&session);
    type Case<'a> = (&'a str, Vec<&'a str>, Vec<&'a str>, Vec<&'a str>);
    let cases: Vec<Case> = vec![
        (
            "planner",
            vec![
                "task",
                "add",
                "--id",
                "Task-3",
                "--story",
                "Story-1",
                "--kind",
                "defect",
                "--increment",
                "Inc-1",
            ],
            vec![],
            vec!["task\tid=Task-3"],
        ),
        (
            "planner",
            vec!["task", "update", "--id", "Task-3", "--depends", "Task-1"],
            vec!["task\tid=Task-3"],
            vec!["task\tid=Task-3"],
        ),
        (
            "orchestrator",
            vec![
                "task",
                "state",
                "--id",
                "Task-1",
                "--to",
                "verified",
                "--changed-file",
                "src/a.rs",
                "--summary",
                "Adds a.",
            ],
            vec!["task\tid=Task-1"],
            vec!["task\tid=Task-1"],
        ),
        (
            "planner",
            vec![
                "story",
                "bring-back",
                "--id",
                "Story-3",
                "--increment",
                "Inc-3",
            ],
            vec!["story\tid=Story-3"],
            vec!["increment\tid=Inc-3", "story\tid=Story-3"],
        ),
        (
            "architect",
            vec!["req", "status", "--id", "Req-4", "--status", "approved"],
            vec!["requirement\tid=Req-4"],
            vec!["requirement\tid=Req-4"],
        ),
        (
            "orchestrator",
            vec![
                "finding",
                "record",
                "--agent",
                "reviewer",
                "--item",
                "Story-2",
                "--location",
                "src/b.rs, fn b",
                "--text",
                "Line one.",
            ],
            vec![],
            vec!["finding\tid=Finding-2"],
        ),
        (
            "orchestrator",
            vec![
                "finding",
                "close",
                "--id",
                "Finding-1",
                "--reason",
                "Fixed.",
            ],
            vec!["finding\tid=Finding-1"],
            vec!["finding\tid=Finding-1"],
        ),
        (
            "orchestrator",
            vec![
                "answer",
                "record",
                "--item",
                "Task-2",
                "--agent",
                "planner",
                "--question",
                "Split the task?",
                "--answer",
                "No.\nKeep it.",
                "--question-id",
                "Q-1",
            ],
            vec!["question\tid=Q-1"],
            vec!["answer\tdate=2026-12-03"],
        ),
    ];
    for (index, (by, command, removed, added)) in cases.iter().enumerate() {
        let before = app.state_text();
        session.change(by, command);
        let after = app.state_text();
        let (was, mut now) = changed_items(&before, &after);
        let request = now.pop().unwrap();
        assert!(
            request.starts_with("request\tid=Story1-"),
            "{command:?}: {request}"
        );
        assert_eq!(was, *removed, "{command:?}");
        // The answer date is the date of the run, so only the record type is compared.
        let now: Vec<String> = now
            .iter()
            .map(|key| {
                if key.starts_with("answer\t") {
                    "answer\tdate=2026-12-03".into()
                } else {
                    key.clone()
                }
            })
            .collect();
        assert_eq!(now, *added, "case {index}: {command:?}");
    }
}

/// Malformed state files beyond the single-field edits of the task tests:
/// the name of the case and the file content.
fn malformed(valid: &str) -> Vec<(&'static str, Vec<u8>)> {
    let half = valid.len() / 2;
    vec![
        ("empty file", Vec::new()),
        ("only a line feed", b"\n".to_vec()),
        (
            "truncated in the middle of a record",
            valid.as_bytes()[..half].to_vec(),
        ),
        (
            "byte order mark",
            [b"\xEF\xBB\xBF".as_slice(), valid.as_bytes()].concat(),
        ),
        (
            "carriage return line ends",
            valid.replace('\n', "\r\n").into_bytes(),
        ),
        (
            "NUL byte in a field",
            valid
                .replacen("Synthetic finding.", "Synthetic\0finding.", 1)
                .into_bytes(),
        ),
        (
            "line feed missing at the end",
            valid.trim_end_matches('\n').as_bytes().to_vec(),
        ),
        (
            "blank line between records",
            valid.replacen("\nstory\t", "\n\nstory\t", 1).into_bytes(),
        ),
        ("duplicate record line", {
            let line = valid
                .lines()
                .find(|line| line.starts_with("story\tid=Story-1\t"))
                .unwrap();
            valid
                .replacen(line, &format!("{line}\n{line}"), 1)
                .into_bytes()
        }),
        (
            "superseded requirement edited to approved with a replacement",
            valid
                .replacen(
                    "id=Req-2\tstatus=superseded",
                    "id=Req-2\tstatus=approved",
                    1,
                )
                .into_bytes(),
        ),
        (
            "trailing space after a field",
            valid
                .replacen("status=retired", "status=retired ", 1)
                .into_bytes(),
        ),
    ]
}

/// WFST-STORY-00001-Criterion-6 with WFST-AR-00019, WFST-AR-00022, WFST-AR-00023,
/// WFST-AR-00044, and WFST-AR-00069: a malformed or hand-edited state file is refused
/// by every command in a new process with a line number and a reason, and nothing changes.
#[test]
fn wfst_story_00001_criterion_6_malformed_files_are_refused_and_left_alone() {
    let app = App::new("story1_malformed");
    let session = Session::new(&app);
    populated(&session);
    let valid = app.state_text();
    let commands: [&[&str]; 4] = [
        &["next"],
        &["task", "show", "--id", "Task-1"],
        &[
            "story",
            "add",
            "--id",
            "Story-9",
            "--increment",
            "Inc-1",
            "--by",
            "planner",
            "--request",
            "Probe-1",
        ],
        &[
            "req",
            "status",
            "--id",
            "Req-4",
            "--status",
            "approved",
            "--by",
            "architect",
            "--request",
            "Probe-2",
        ],
    ];
    for (case, content) in malformed(&valid) {
        fs::write(app.state(), &content).unwrap();
        for args in commands {
            let message = session.refused(args);
            assert!(message.starts_with("422 "), "{case}, {args:?}: {message}");
            let first = message.lines().next().unwrap();
            assert!(
                first.contains("line ") && first.chars().any(|c| c.is_ascii_digit()),
                "{case}, {args:?}: no line number in {first:?}"
            );
            assert!(!first.contains('\0'), "{case}: raw NUL echoed");
        }
        assert_eq!(fs::read(app.state()).unwrap(), content, "{case}");
    }
    fs::write(app.state(), &valid).unwrap();
    session.read(&["next"]);
}
