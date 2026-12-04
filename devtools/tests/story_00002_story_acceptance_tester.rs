//! Story acceptance cases for WFST-STORY-00002, run by the tester through the binary.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`: WFST-FR-00013, WFST-FR-00014,
//! WFST-FR-00018, WFST-FR-00205, WFST-FR-00206, WFST-FR-00002 to WFST-FR-00005,
//! WFST-FR-00195, WFST-FR-00197, WFST-FR-00198, WFST-AR-00004,
//! WFST-AR-00006, WFST-AR-00008, WFST-AR-00033, WFST-AR-00050,
//! WFST-AR-00055 to WFST-AR-00057, WFST-AR-00093, WFST-AR-00098, and WFST-AR-00159,
//! for WFST-STORY-00002-Criterion-1 to Criterion-8 in `devtools/docs/USER_STORIES.md`.
//! These cases cross the tasks of the story:
//! every state-changing command, not only the task commands,
//! and a task workflow over several tasks in which every step checks the other tasks.
//! Each command runs in a new process, as an agent runs it.
//! Each test name starts with the criterion or requirement ID it verifies.
//! All data is synthetic.

mod cli_support;

use std::fs;
use std::process::{Command, Output};

use cli_support::{App, CHANGE_COMMANDS, tree};

/// The callers that WFST-FR-00198 refuses, a near miss of an allowed name included.
const OTHER_CALLERS: [&str; 4] = ["developer", "tester", "reviewer", "Planner"];

/// The value of a flag that takes no value.
const SWITCH: &str = "\u{0}switch";

fn bin(app: &App, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_planstatemachine"))
        .current_dir(&app.root)
        .args(args)
        .args(["--app", &app.app_arg()])
        .output()
        .unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// Every entry below the test directory with its content.
fn snapshot(app: &App) -> Vec<(String, Option<Vec<u8>>)> {
    tree(&app.root)
        .into_iter()
        .map(|entry| {
            let content = fs::read(app.root.join(&entry)).ok();
            (entry, content)
        })
        .collect()
}

/// Exit 0, nothing on standard error; returns standard output.
fn accepted(app: &App, args: &[&str]) -> String {
    let output = bin(app, args);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{args:?}: {}",
        text(&output.stderr)
    );
    assert!(
        output.stderr.is_empty(),
        "{args:?}: {}",
        text(&output.stderr)
    );
    text(&output.stdout)
}

/// Exit 4, nothing on standard output, a one-line reason after `status`,
/// and no change to any file of the test directory.
/// Returns standard error.
fn refused(app: &App, args: &[&str], status: &str) -> String {
    let before = snapshot(app);
    let output = bin(app, args);
    let message = text(&output.stderr);
    assert_eq!(output.status.code(), Some(4), "{args:?}: {message}");
    assert!(
        output.stdout.is_empty(),
        "{args:?}: {}",
        text(&output.stdout)
    );
    assert!(
        message.starts_with(status),
        "{args:?}: expected {status}, got {message}"
    );
    assert_eq!(message.lines().count(), 1, "{args:?}: {message}");
    assert_eq!(snapshot(app), before, "{args:?}: files changed");
    message
}

fn revision(app: &App) -> String {
    accepted(app, &["revision"])
}

/// One state-changing command: its words, then its flags.
/// The first flag is a required flag of the command.
struct Change {
    words: Vec<&'static str>,
    flags: Vec<(&'static str, String)>,
    by: &'static str,
}

impl Change {
    fn new(words: &[&'static str], flags: &[(&'static str, &str)], by: &'static str) -> Self {
        Self {
            words: words.to_vec(),
            flags: flags
                .iter()
                .map(|(flag, value)| (*flag, (*value).to_owned()))
                .collect(),
            by,
        }
    }

    fn name(&self) -> String {
        self.words.join(" ")
    }

    /// The command with the given flags dropped or replaced,
    /// a request ID, and a caller when `by` is given.
    fn args(
        &self,
        skip_first: bool,
        first_value: Option<&str>,
        request: &str,
        by: Option<&str>,
    ) -> Vec<String> {
        let mut args: Vec<String> = self.words.iter().map(|word| (*word).to_owned()).collect();
        for (index, (flag, value)) in self.flags.iter().enumerate() {
            if index == 0 && skip_first {
                continue;
            }
            let value = match (index, first_value) {
                (0, Some(replacement)) => replacement,
                _ => value.as_str(),
            };
            args.push((*flag).to_owned());
            if value != SWITCH {
                args.push(value.to_owned());
            }
        }
        args.push("--request".to_owned());
        args.push(request.to_owned());
        if let Some(by) = by {
            args.push("--by".to_owned());
            args.push(by.to_owned());
        }
        args
    }
}

fn strs(args: &[String]) -> Vec<&str> {
    args.iter().map(String::as_str).collect()
}

/// A valid sequence that uses every state-changing command of WFST-AR-00093 but `import`.
fn change_sequence() -> Vec<Change> {
    let task = |id: &str, story: &str| {
        vec![
            ("--id", id.to_owned()),
            ("--story", story.to_owned()),
            ("--kind", "story".to_owned()),
            ("--increment", "Inc-1".to_owned()),
            ("--done-when", "Criterion-1".to_owned()),
            ("--covers", "Req-1".to_owned()),
        ]
    };
    let task_add = |id: &str, story: &str| Change {
        words: vec!["task", "add"],
        flags: task(id, story),
        by: "planner",
    };
    vec![
        Change::new(
            &["req", "status"],
            &[("--id", "Req-1"), ("--status", "draft")],
            "architect",
        ),
        Change::new(
            &["req", "status"],
            &[("--id", "Req-1"), ("--status", "approved")],
            "architect",
        ),
        Change::new(
            &["story", "add"],
            &[("--id", "Story-1"), ("--increment", "Inc-1")],
            "planner",
        ),
        Change::new(
            &["story", "add"],
            &[("--id", "Story-2"), ("--increment", "Inc-1")],
            "planner",
        ),
        task_add("Task-1", "Story-1"),
        task_add("Task-2", "Story-2"),
        Change::new(
            &["answer", "record"],
            &[
                ("--item", "plan"),
                ("--agent", "orchestrator"),
                ("--question", "Approve the plan?"),
                ("--answer", "Yes."),
                ("--approves-plan", SWITCH),
            ],
            "orchestrator",
        ),
        Change::new(
            &["question", "add"],
            &[
                ("--id", "Q-1"),
                ("--item", "Task-1"),
                ("--text", "Split the task?"),
                ("--option", "yes"),
                ("--option", "no"),
                ("--default", "no"),
            ],
            "planner",
        ),
        Change::new(
            &["answer", "record"],
            &[
                ("--item", "Task-1"),
                ("--question-id", "Q-1"),
                ("--agent", "planner"),
                ("--question", "Split the task?"),
                ("--answer", "No."),
            ],
            "orchestrator",
        ),
        Change::new(
            &["task", "update"],
            &[("--id", "Task-1"), ("--finding", "Defect-1")],
            "orchestrator",
        ),
        Change::new(
            &["task", "state"],
            &[("--id", "Task-1"), ("--to", "in-progress")],
            "orchestrator",
        ),
        Change::new(
            &["task", "state"],
            &[
                ("--id", "Task-1"),
                ("--to", "verified"),
                ("--changed-file", "src/a.rs"),
                ("--summary", "Adds a"),
            ],
            "orchestrator",
        ),
        Change::new(
            &["task", "state"],
            &[("--id", "Task-1"), ("--to", "done")],
            "orchestrator",
        ),
        Change::new(
            &["finding", "record"],
            &[
                ("--item", "Task-1"),
                ("--agent", "tester"),
                ("--location", "src/a.rs, fn main"),
                ("--text", "Synthetic finding outside the scope"),
            ],
            "orchestrator",
        ),
        Change::new(
            &["finding", "close"],
            &[("--id", "Finding-1"), ("--reason", "Fixed")],
            "orchestrator",
        ),
        Change::new(
            &["finding", "reopen"],
            &[("--id", "Finding-1"), ("--reason", "Back")],
            "orchestrator",
        ),
        Change::new(&["story", "defer"], &[("--id", "Story-2")], "planner"),
        Change::new(
            &["story", "bring-back"],
            &[("--id", "Story-2"), ("--increment", "Inc-1")],
            "planner",
        ),
        Change::new(&["story", "retire"], &[("--id", "Story-2")], "planner"),
        Change::new(
            &["acceptance", "record"],
            &[("--story", "Story-1"), ("--result", "passed")],
            "orchestrator",
        ),
        Change::new(&["story", "reopen"], &[("--id", "Story-1")], "planner"),
    ]
}

/// WFST-AR-00159 for an accepted change: zero or one result line, then gate lines,
/// then the next-step signal with its detail lines, which equal the answer of `next`.
fn assert_output_order(app: &App, name: &str, output: &str) {
    let mut lines = output.lines().peekable();
    let result =
        lines.next_if(|line| line.starts_with("Finding: ") || line.starts_with("Imported: "));
    let gates: Vec<&str> = std::iter::from_fn(|| {
        lines.next_if(|line| {
            line.starts_with("Story done: ") || line.starts_with("Increment done: ")
        })
    })
    .collect();
    let has_result = name.starts_with("finding ") || name == "import";
    assert_eq!(result.is_some(), has_result, "{name}: {output:?}");
    if name == "acceptance record" {
        // The passed story closes its increment in the sequence of `change_sequence`.
        assert_eq!(
            gates,
            ["Story done: Story-1", "Increment done: Inc-1"],
            "{output:?}"
        );
    }
    let mut signal = String::new();
    for line in lines {
        signal.push_str(line);
        signal.push('\n');
    }
    assert_eq!(
        signal,
        accepted(app, &["next"]),
        "{name}: result {result:?}, gates {gates:?}, output {output:?}"
    );
}

/// Runs one change through every refusal of Criterion-4, Criterion-7, and Criterion-8,
/// then accepts it, then repeats it as after a lost response, Criterion-6.
/// Every refusal exits 4 and every accepted run exits 0, Criterion-5.
/// Each malformed value passes the request log, so the refusal comes from the value check
/// of the first flag, WFST-AR-00033, and the reason names that flag.
fn prove_change(app: &App, change: &Change, number: usize, malformed: &[&str]) {
    let name = change.name();
    // Criterion-7, WFST-FR-00197: no caller, an empty caller, a blank caller.
    refused(
        app,
        &strs(&change.args(false, None, "Probe-1", None)),
        "400 Bad Request: ",
    );
    for blank in ["", " "] {
        refused(
            app,
            &strs(&change.args(false, None, "Probe-1", Some(blank))),
            "400 Bad Request: ",
        );
    }
    // Criterion-8, WFST-FR-00198.
    for caller in OTHER_CALLERS {
        let line = refused(
            app,
            &strs(&change.args(false, None, "Probe-1", Some(caller))),
            "403 Forbidden: ",
        );
        assert!(line.contains(caller), "{name}: {line}");
    }
    // Criterion-4: unknown flag, missing required flag, malformed value, missing request ID.
    let mut unknown_flag = change.args(false, None, "Probe-1", Some(change.by));
    unknown_flag.extend(["--force".to_owned(), "yes".to_owned()]);
    refused(app, &strs(&unknown_flag), "400 Bad Request: ");
    refused(
        app,
        &strs(&change.args(true, None, "Probe-1", Some(change.by))),
        "400 Bad Request: ",
    );
    let flag_reason = format!("400 Bad Request: flag {}", change.flags[0].0);
    for value in malformed {
        let line = refused(
            app,
            &strs(&change.args(false, Some(value), "Probe-1", Some(change.by))),
            &flag_reason,
        );
        let after_flag = &line[flag_reason.len()..];
        assert!(
            after_flag.starts_with(':') || after_flag.starts_with(' '),
            "{name}: {value:?}: {line}"
        );
    }
    let mut no_request = change.args(false, None, "Probe-1", Some(change.by));
    let at = no_request
        .iter()
        .position(|arg| arg == "--request")
        .unwrap();
    no_request.drain(at..at + 2);
    refused(app, &strs(&no_request), "400 Bad Request: ");
    // The allowed caller is accepted.
    let request = format!("Accept-{number}");
    let before = revision(app);
    let args = change.args(false, None, &request, Some(change.by));
    let first = accepted(app, &strs(&args));
    assert!(!first.is_empty(), "{name}: no output");
    assert_output_order(app, &name, &first);
    let after = revision(app);
    assert_ne!(after, before, "{name}: not applied");
    // Criterion-6: the same command again changes nothing and answers as the first run.
    let files = snapshot(app);
    assert_eq!(accepted(app, &strs(&args)), first, "{name}: replay output");
    assert_eq!(snapshot(app), files, "{name}: replay changed a file");
    assert_eq!(revision(app), after, "{name}: replay applied twice");
}

// WFST-STORY-00002-Criterion-4 to Criterion-8 on every state-changing command.

#[test]
fn wfst_story_00002_criterion_4_to_8_every_change_command_is_guarded_and_applied_once() {
    let app = App::new("story_00002_acceptance_every_change");
    let mut seen: Vec<String> = Vec::new();
    // The first flag of every command but `import` takes an identifier, WFST-AR-00033:
    // a leading hyphen, a space, and 65 characters each break the rule.
    let too_long = "a".repeat(65);
    let malformed = ["-a", "a b", too_long.as_str()];
    for (number, change) in change_sequence().iter().enumerate() {
        prove_change(&app, change, number, &malformed);
        seen.push(change.name());
    }
    // `import` needs an empty plan, so it runs in a second application.
    let empty = App::new("story_00002_acceptance_import");
    let file = empty.docs().join("plan_import.txt");
    fs::write(
        &file,
        "planstatemachine-state 1\nincrement\tid=Inc-1\nrequirement\tid=Req-1\tstatus=approved\nstory\tid=Story-1\tincrement=Inc-1\tplacement=active\tacceptance=pending\tfailed=0\ntask\tid=Task-1\tstory=Story-1\tkind=story\tincrement=Inc-1\tstate=planned\n",
    )
    .unwrap();
    let import = Change {
        words: vec!["import"],
        flags: vec![("--file", file.display().to_string())],
        by: "planner",
    };
    // An empty path is a malformed value of `--file`.
    prove_change(&empty, &import, 0, &[""]);
    seen.push(import.name());
    seen.sort();
    seen.dedup();
    let mut expected: Vec<String> = CHANGE_COMMANDS
        .iter()
        .map(|name| (*name).to_owned())
        .collect();
    expected.sort();
    assert_eq!(seen, expected);
    let shown = accepted(&empty, &["task", "show", "--id", "Task-1"]);
    assert!(shown.contains("State: planned"), "{shown}");
}

// WFST-STORY-00002-Criterion-4: an unknown command name changes nothing,
// with and without a state file.

#[test]
fn wfst_story_00002_criterion_4_unknown_command_names_change_nothing() {
    let app = App::new("story_00002_acceptance_unknown_command");
    for args in [
        &[
            "tasks",
            "state",
            "--id",
            "Task-1",
            "--to",
            "planned",
            "--request",
            "Probe-1",
            "--by",
            "planner",
        ][..],
        &[
            "task",
            "start",
            "--id",
            "Task-1",
            "--request",
            "Probe-1",
            "--by",
            "planner",
        ][..],
        &[
            "state",
            "--id",
            "Task-1",
            "--to",
            "planned",
            "--request",
            "Probe-1",
            "--by",
            "planner",
        ][..],
        &[
            "task",
            "--id",
            "Task-1",
            "--request",
            "Probe-1",
            "--by",
            "planner",
        ][..],
    ] {
        refused(&app, args, "400 Bad Request: ");
    }
    assert_eq!(app.tree(), vec!["app", "app/docs"]);
}

// WFST-STORY-00002-Criterion-1 to Criterion-3, Criterion-5, and Criterion-6 together:
// the task workflow of the state machine draft over four tasks, scenarios b and c.

/// The `task show` output of every task, by task ID.
fn every_task(app: &App, tasks: &[&str]) -> Vec<(String, String)> {
    tasks
        .iter()
        .map(|task| {
            (
                (*task).to_owned(),
                accepted(app, &["task", "show", "--id", task]),
            )
        })
        .collect()
}

fn state_line(shown: &str) -> &str {
    shown
        .lines()
        .find(|line| line.starts_with("State: "))
        .unwrap()
}

#[test]
fn wfst_story_00002_criteria_1_2_3_task_workflow_over_four_tasks() {
    const TASKS: [&str; 4] = ["Task-1", "Task-2", "Task-3", "Task-4"];
    let app = App::new("story_00002_acceptance_workflow");
    let setup = change_sequence();
    for (number, change) in setup.iter().take(5).enumerate() {
        accepted(
            &app,
            &strs(&change.args(false, None, &format!("Setup-{number}"), Some(change.by))),
        );
    }
    for (task, depends) in [
        ("Task-2", Some("Task-1")),
        ("Task-3", None),
        ("Task-4", Some("Task-3")),
    ] {
        let mut args = vec![
            "task",
            "add",
            "--id",
            task,
            "--story",
            "Story-1",
            "--kind",
            "story",
            "--increment",
            "Inc-1",
            "--done-when",
            "Criterion-1",
            "--covers",
            "Req-1",
        ];
        if let Some(depends) = depends {
            args.extend(["--depends", depends]);
        }
        args.extend(["--request", task, "--by", "planner"]);
        accepted(&app, &args);
    }
    accepted(
        &app,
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
            "--request",
            "Approve-1",
            "--by",
            "orchestrator",
        ],
    );
    // An allowed change refused under WFST-FR-00014 leaves every task unchanged.
    let before = every_task(&app, &TASKS);
    refused(
        &app,
        &[
            "task",
            "state",
            "--id",
            "Task-2",
            "--to",
            "in-progress",
            "--request",
            "Early-1",
            "--by",
            "orchestrator",
        ],
        "409 Conflict: ",
    );
    assert_eq!(every_task(&app, &TASKS), before);
    // Each step: task, target, and the current state when the step is refused.
    let steps: [(&str, &str, Option<&str>); 16] = [
        ("Task-1", "verified", Some("planned")),
        ("Task-1", "in-progress", None),
        ("Task-3", "waiting", None),
        ("Task-3", "in-progress", Some("waiting")),
        ("Task-1", "verified", None),
        ("Task-1", "in-progress", None),
        ("Task-1", "verified", None),
        ("Task-1", "done", None),
        ("Task-1", "planned", Some("done")),
        ("Task-2", "in-progress", None),
        ("Task-3", "planned", None),
        ("Task-2", "planned", None),
        ("Task-3", "retired", None),
        ("Task-3", "planned", Some("retired")),
        ("Task-2", "waiting", None),
        // Task-4 no longer waits for the retired Task-3, WFST-FR-00014 and WFST-FR-00018.
        ("Task-4", "in-progress", None),
    ];
    for (index, (task, to, refused_from)) in steps.into_iter().enumerate() {
        let mut args = vec!["task", "state", "--id", task, "--to", to];
        if to == "waiting" {
            args.extend(["--reason", "Waits for the product owner"]);
        }
        let request = format!("Step-{index}");
        args.extend(["--request", &request, "--by", "orchestrator"]);
        let before = every_task(&app, &TASKS);
        match refused_from {
            Some(from) => {
                // Criterion-2 and WFST-FR-00205, with the exact message.
                let line = refused(&app, &args, "409 Conflict: ");
                assert_eq!(
                    line,
                    format!("409 Conflict: task {task} cannot change from {from} to {to}\n")
                );
                assert_eq!(every_task(&app, &TASKS), before, "step {index}");
            }
            None => {
                // Criterion-1, then Criterion-6 after a lost response.
                let first = accepted(&app, &args);
                let after = every_task(&app, &TASKS);
                let files = snapshot(&app);
                assert_eq!(accepted(&app, &args), first, "step {index}");
                assert_eq!(snapshot(&app), files, "step {index}");
                for ((id, old), (_, new)) in before.iter().zip(&after) {
                    if id == task {
                        assert_eq!(state_line(new), format!("State: {to}"), "step {index}");
                    } else {
                        // Criterion-3 and WFST-FR-00206: every field of every other task
                        // stays, other than the dependency on a retired task, WFST-FR-00018.
                        let kept = |shown: &str| {
                            shown
                                .lines()
                                .filter(|line| {
                                    !(to == "retired" && *line == format!("Depends on: {task}"))
                                })
                                .map(str::to_owned)
                                .collect::<Vec<_>>()
                        };
                        assert_eq!(kept(new), kept(old), "step {index}: {id}");
                        assert_eq!(state_line(new), state_line(old), "step {index}: {id}");
                    }
                }
                if to == "retired" {
                    // WFST-FR-00018: the dependent Task-4 loses the dependency on Task-3.
                    let depends = format!("Depends on: {task}");
                    let (_, old) = &before[3];
                    let (_, new) = &after[3];
                    assert!(old.lines().any(|line| line == depends), "{old}");
                    assert!(!new.lines().any(|line| line == depends), "{new}");
                }
            }
        }
    }
    let states: Vec<String> = every_task(&app, &TASKS)
        .iter()
        .map(|(_, shown)| state_line(shown).to_owned())
        .collect();
    assert_eq!(
        states,
        [
            "State: done",
            "State: waiting",
            "State: retired",
            "State: in-progress"
        ]
    );
}

// WFST-FR-00205 and WFST-AR-00098 through the binary: a line feed in a task ID, a state,
// or a caller cannot forge a refusal line, and the refusal changes nothing.

#[test]
fn wfst_fr_00205_wfst_ar_00098_injected_line_feed_cannot_forge_a_refusal_line() {
    let app = App::new("story_00002_acceptance_forged_line");
    for (number, change) in change_sequence().iter().take(6).enumerate() {
        accepted(
            &app,
            &strs(&change.args(false, None, &format!("Setup-{number}"), Some(change.by))),
        );
    }
    let forged = "409 Conflict: task Task-2 cannot change from planned to done";
    let injected_id = format!("Task-1\n{forged}");
    let injected_to = format!("done\n{forged}");
    let injected_by = format!("planner\n{forged}");
    for args in [
        vec![
            "task",
            "state",
            "--id",
            &injected_id,
            "--to",
            "done",
            "--request",
            "Probe-1",
            "--by",
            "planner",
        ],
        vec![
            "task",
            "state",
            "--id",
            "Task-1",
            "--to",
            &injected_to,
            "--request",
            "Probe-1",
            "--by",
            "planner",
        ],
        vec![
            "task",
            "state",
            "--id",
            "Task-1",
            "--to",
            "done",
            "--request",
            "Probe-1",
            "--by",
            &injected_by,
        ],
    ] {
        let before = snapshot(&app);
        let output = bin(&app, &args);
        let message = text(&output.stderr);
        assert_eq!(output.status.code(), Some(4), "{message}");
        assert!(output.stdout.is_empty());
        assert_eq!(message.lines().count(), 1, "{message}");
        assert!(!message.starts_with("409 "), "{message}");
        assert!(!message.lines().any(|line| line == forged), "{message}");
        assert_eq!(snapshot(&app), before, "{args:?}");
    }
}
