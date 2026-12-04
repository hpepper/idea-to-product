//! Recorded stories, tasks, requirements, and security findings stay under their IDs.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`:
//! WFST-FR-00202, with WFST-STORY-00001-Criterion-1 and WFST-STORY-00001-Criterion-7
//! in `devtools/docs/USER_STORIES.md`.
//! Each case builds the same plan through the command line entry point, runs one later
//! command, and reads the state file again, as a restarted tool would.
//! Each test name starts with the requirement ID it verifies.
//! All data is synthetic.

mod cli_support;

use cli_support::{App, approved_plan};
use devtools::plan::Plan;

/// Builds a plan that holds every kind and status of recorded item:
/// - requirements Req-1 and Req-3 approved, Req-2 draft, Req-4 retired,
///   and Req-5 superseded by Req-3;
/// - stories Story-1 and Story-2 active, Story-3 deferred, and Story-4 retired;
/// - tasks Task-1 and Task-2 planned, and Task-3 retired;
/// - Finding-1 open and Finding-2 closed;
/// - the plan approval answer and the pending question Q-1.
fn recorded_plan(app: &App) {
    approved_plan(app);
    for (requirement, statuses) in [
        ("Req-2", &["draft"][..]),
        ("Req-3", &["draft", "approved"][..]),
        ("Req-4", &["draft", "retired"][..]),
        ("Req-5", &["draft", "approved"][..]),
    ] {
        for status in statuses {
            app.change(&["req", "status", "--id", requirement, "--status", status]);
        }
    }
    app.change(&[
        "req",
        "status",
        "--id",
        "Req-5",
        "--status",
        "superseded",
        "--replaced-by",
        "Req-3",
    ]);
    app.change(&["story", "add", "--id", "Story-2", "--increment", "Inc-1"]);
    app.change(&["story", "add", "--id", "Story-3", "--increment", "Inc-2"]);
    app.change(&["story", "defer", "--id", "Story-3"]);
    app.change(&["story", "add", "--id", "Story-4", "--increment", "Inc-2"]);
    app.change(&["story", "retire", "--id", "Story-4"]);
    for task in ["Task-2", "Task-3"] {
        app.change(&[
            "task",
            "add",
            "--id",
            task,
            "--story",
            "Story-2",
            "--kind",
            "story",
            "--increment",
            "Inc-1",
            "--done-when",
            "Criterion-1",
            "--covers",
            "Req-3",
        ]);
    }
    app.change(&["task", "state", "--id", "Task-3", "--to", "retired"]);
    for (location, text) in [
        ("src/a.rs, fn first", "Open"),
        ("src/b.rs, fn second", "Closed"),
    ] {
        app.change(&[
            "finding",
            "record",
            "--agent",
            "developer",
            "--item",
            "Task-1",
            "--location",
            location,
            "--text",
            text,
        ]);
    }
    app.change(&["finding", "close", "--id", "Finding-2", "--reason", "Fixed"]);
    app.change(&[
        "question",
        "add",
        "--id",
        "Q-1",
        "--item",
        "Story-2",
        "--text",
        "Keep Story-2?",
        "--option",
        "yes",
        "--option",
        "no",
        "--default",
        "yes",
    ]);
}

/// The commands that take Task-1 to done, so that Story-1 is ready for acceptance.
const TASK_1_DONE: [&[&str]; 3] = [
    &["task", "state", "--id", "Task-1", "--to", "in-progress"],
    &["task", "state", "--id", "Task-1", "--to", "verified"],
    &["task", "state", "--id", "Task-1", "--to", "done"],
];

const STORY_1_ACCEPTED: &[&str] = &[
    "acceptance",
    "record",
    "--story",
    "Story-1",
    "--result",
    "passed",
    "--test-file",
    "tests/a.rs",
];

/// One later command, with the commands that prepare for it
/// and the IDs of the recorded items that the command may change.
struct Case {
    name: &'static str,
    setup: Vec<&'static [&'static str]>,
    command: &'static [&'static str],
    changes: &'static [&'static str],
}

/// One case for each kind of state-changing command of WFST-AR-00093.
fn change_cases() -> Vec<Case> {
    let case = |name, command, changes| Case {
        name,
        setup: Vec::new(),
        command,
        changes,
    };
    let mut task_1_done = TASK_1_DONE.to_vec();
    let mut story_1_accepted = TASK_1_DONE.to_vec();
    story_1_accepted.push(STORY_1_ACCEPTED);
    vec![
        case(
            "story add",
            &["story", "add", "--id", "Story-5", "--increment", "Inc-2"],
            &[],
        ),
        // Deferral retires the unfinished Task-2 of Story-2.
        case(
            "story defer",
            &["story", "defer", "--id", "Story-2"],
            &["Story-2", "Task-2"],
        ),
        case(
            "story bring-back",
            &[
                "story",
                "bring-back",
                "--id",
                "Story-3",
                "--increment",
                "Inc-1",
            ],
            &["Story-3"],
        ),
        // Retirement retires the unfinished Task-2 of Story-2.
        case(
            "story retire",
            &["story", "retire", "--id", "Story-2"],
            &["Story-2", "Task-2"],
        ),
        Case {
            name: "story reopen",
            setup: std::mem::take(&mut story_1_accepted),
            command: &["story", "reopen", "--id", "Story-1", "--recheck", "Req-1"],
            changes: &["Story-1"],
        },
        case(
            "task add",
            &[
                "task",
                "add",
                "--id",
                "Task-4",
                "--story",
                "Story-1",
                "--kind",
                "story",
                "--increment",
                "Inc-1",
                "--done-when",
                "Criterion-2",
                "--covers",
                "Req-1",
            ],
            &[],
        ),
        case(
            "task update",
            &[
                "task",
                "update",
                "--id",
                "Task-2",
                "--done-when",
                "Criterion-2",
            ],
            &["Task-2"],
        ),
        case(
            "task state",
            &["task", "state", "--id", "Task-1", "--to", "in-progress"],
            &["Task-1"],
        ),
        Case {
            name: "acceptance record",
            setup: std::mem::take(&mut task_1_done),
            command: STORY_1_ACCEPTED,
            changes: &["Story-1"],
        },
        case(
            "question add",
            &[
                "question",
                "add",
                "--id",
                "Q-2",
                "--item",
                "Task-2",
                "--text",
                "Split Task-2?",
                "--option",
                "yes",
                "--default",
                "yes",
            ],
            &[],
        ),
        case(
            "answer record",
            &[
                "answer",
                "record",
                "--item",
                "Story-2",
                "--agent",
                "orchestrator",
                "--question",
                "Keep Story-2?",
                "--answer",
                "yes",
                "--question-id",
                "Q-1",
            ],
            &[],
        ),
        case(
            "req status on a recorded requirement",
            &["req", "status", "--id", "Req-2", "--status", "approved"],
            &["Req-2"],
        ),
        case(
            "req status on a new requirement",
            &["req", "status", "--id", "Req-6", "--status", "draft"],
            &[],
        ),
        case(
            "finding record",
            &[
                "finding",
                "record",
                "--agent",
                "tester",
                "--item",
                "Story-2",
                "--location",
                "src/c.rs, fn third",
                "--text",
                "New",
            ],
            &[],
        ),
        case(
            "finding close",
            &["finding", "close", "--id", "Finding-1", "--reason", "Fixed"],
            &["Finding-1"],
        ),
        case(
            "finding reopen",
            &[
                "finding",
                "reopen",
                "--id",
                "Finding-2",
                "--reason",
                "Regression",
            ],
            &["Finding-2"],
        ),
    ]
}

/// Read-only commands of WFST-AR-00093 that name an application.
const READ_COMMANDS: [&[&str]; 9] = [
    &["next"],
    &["revision"],
    &["report"],
    &["question", "list"],
    &["finding", "list"],
    &[
        "finding",
        "find",
        "--location",
        "src/a.rs, fn first",
        "--text",
        "Open",
    ],
    &["task", "show", "--id", "Task-1"],
    &["story", "show", "--id", "Story-1"],
    &["answer", "find", "--item", "plan"],
];

/// Refused commands, one per refused kind of change, with the expected status code.
const REFUSED_COMMANDS: [(&[&str], u16); 8] = [
    (
        &["import", "--file", "plan.md", "--request", "Probe-1"],
        409,
    ),
    (
        &[
            "story",
            "add",
            "--id",
            "Story-1",
            "--increment",
            "Inc-1",
            "--request",
            "Probe-1",
        ],
        409,
    ),
    (
        &["story", "retire", "--id", "Story-4", "--request", "Probe-1"],
        409,
    ),
    (
        &[
            "task",
            "state",
            "--id",
            "Task-3",
            "--to",
            "planned",
            "--request",
            "Probe-1",
        ],
        409,
    ),
    (
        &[
            "req",
            "status",
            "--id",
            "Req-4",
            "--status",
            "approved",
            "--request",
            "Probe-1",
        ],
        409,
    ),
    (
        &[
            "req",
            "status",
            "--id",
            "Req-5",
            "--status",
            "draft",
            "--request",
            "Probe-1",
        ],
        409,
    ),
    (
        &[
            "finding",
            "close",
            "--id",
            "Finding-2",
            "--reason",
            "Again",
            "--request",
            "Probe-1",
        ],
        409,
    ),
    (
        &[
            "finding",
            "reopen",
            "--id",
            "Finding-1",
            "--reason",
            "Again",
            "--request",
            "Probe-1",
        ],
        409,
    ),
];

/// The ID and the stored item of each recorded story, task, requirement, and finding,
/// in plan order, so that a renumbered or reordered item shows as a difference.
fn recorded_items(plan: &Plan) -> Vec<(String, String)> {
    let stories = plan
        .stories()
        .iter()
        .map(|story| (story.id.to_string(), format!("{story:?}")));
    let tasks = plan
        .tasks()
        .iter()
        .map(|task| (task.id.to_string(), format!("{task:?}")));
    let requirements = plan
        .requirements()
        .iter()
        .map(|requirement| (requirement.id.to_string(), format!("{requirement:?}")));
    let findings = plan
        .findings()
        .iter()
        .map(|finding| (finding.id.to_string(), format!("{finding:?}")));
    stories
        .chain(tasks)
        .chain(requirements)
        .chain(findings)
        .collect()
}

/// The recorded IDs of each kind, in plan order.
fn ids_by_kind(plan: &Plan) -> [Vec<String>; 4] {
    [
        plan.stories()
            .iter()
            .map(|item| item.id.to_string())
            .collect(),
        plan.tasks()
            .iter()
            .map(|item| item.id.to_string())
            .collect(),
        plan.requirements()
            .iter()
            .map(|item| item.id.to_string())
            .collect(),
        plan.findings()
            .iter()
            .map(|item| item.id.to_string())
            .collect(),
    ]
}

/// Checks WFST-FR-00202 for one command:
/// every item recorded before keeps its ID, its kind, and its place in the plan order,
/// and every item the command does not change reads back unchanged.
fn assert_items_kept(before: &Plan, after: &Plan, changes: &[&str], context: &str) {
    for (kind, (old, new)) in ids_by_kind(before)
        .iter()
        .zip(ids_by_kind(after))
        .enumerate()
    {
        assert!(
            new.starts_with(old),
            "{context}: kind {kind} was {old:?}, is now {new:?}"
        );
    }
    let after_items = recorded_items(after);
    for (id, item) in recorded_items(before) {
        if changes.contains(&id.as_str()) {
            continue;
        }
        let kept = after_items.iter().find(|(new_id, _)| *new_id == id);
        assert_eq!(kept, Some(&(id.clone(), item)), "{context}: {id} changed");
    }
}

#[test]
fn wfst_fr_00202_every_change_command_keeps_recorded_items_under_their_ids() {
    for case in change_cases() {
        let app = App::new(&format!("recorded_{}", case.name.replace(' ', "_")));
        recorded_plan(&app);
        for setup in &case.setup {
            app.change(setup);
        }
        let before = app.plan();
        app.change(case.command);
        let after = app.plan();
        assert_items_kept(&before, &after, case.changes, case.name);
        // Answers are never dropped; only an answered question leaves the pending list.
        assert!(
            after.answers().starts_with(before.answers()),
            "{}",
            case.name
        );
        if case.name != "answer record" {
            assert!(
                after.questions().starts_with(before.questions()),
                "{}",
                case.name
            );
        }
    }
}

#[test]
fn wfst_fr_00202_changed_items_keep_their_ids_and_identity() {
    let app = App::new("recorded_identity");
    recorded_plan(&app);
    let before = app.plan();
    app.change(&["story", "defer", "--id", "Story-2"]);
    app.change(&["req", "status", "--id", "Req-2", "--status", "approved"]);
    app.change(&["finding", "close", "--id", "Finding-1", "--reason", "Fixed"]);
    let after = app.plan();
    assert_eq!(ids_by_kind(&after), ids_by_kind(&before));
    let task = |plan: &Plan| {
        plan.tasks()
            .iter()
            .find(|task| task.id.as_str() == "Task-2")
            .map(|task| (task.story.clone(), task.kind, task.covers.clone()))
            .unwrap()
    };
    assert_eq!(task(&after), task(&before));
    let finding = |plan: &Plan| {
        plan.findings()
            .iter()
            .find(|finding| finding.id.as_str() == "Finding-1")
            .map(|finding| {
                (
                    finding.location.clone(),
                    finding.text.clone(),
                    finding.date.clone(),
                )
            })
            .unwrap()
    };
    assert_eq!(finding(&after), finding(&before));
}

#[test]
fn wfst_fr_00202_read_commands_leave_every_recorded_item_unchanged() {
    let app = App::new("recorded_read");
    recorded_plan(&app);
    let before = app.plan();
    let state = app.state_text();
    for command in READ_COMMANDS {
        app.ok(command);
        assert_eq!(app.state_text(), state, "{command:?}");
        assert_eq!(app.plan(), before, "{command:?}");
    }
}

#[test]
fn wfst_fr_00202_refused_commands_leave_every_recorded_item_unchanged() {
    let app = App::new("recorded_refused");
    recorded_plan(&app);
    std::fs::write(app.root.join("plan.md"), "").unwrap();
    let before = app.plan();
    for (command, status) in REFUSED_COMMANDS {
        let mut args = command.to_vec();
        let file = app.root.join("plan.md").display().to_string();
        if let Some(position) = args.iter().position(|arg| *arg == "plan.md") {
            args[position] = &file;
        }
        app.refused(&args, status);
        assert_eq!(app.plan(), before, "{command:?}");
    }
}

/// WFST-STORY-00001-Criterion-1: a restart reads back every item, answer,
/// and pending question unchanged.
#[test]
fn wfst_fr_00202_restart_reads_back_every_recorded_item_answer_and_question() {
    let app = App::new("recorded_restart");
    recorded_plan(&app);
    let saved = app.plan();
    let report = std::fs::read_to_string(app.report()).unwrap();
    // A new process reads only the state file, so a second read stands for a restart.
    let restarted = app.plan();
    assert_eq!(restarted, saved);
    assert_eq!(
        ids_by_kind(&restarted),
        [
            vec!["Story-1", "Story-2", "Story-3", "Story-4"],
            vec!["Task-1", "Task-2", "Task-3"],
            vec!["Req-1", "Req-2", "Req-3", "Req-4", "Req-5"],
            vec!["Finding-1", "Finding-2"],
        ]
        .map(|ids| ids.into_iter().map(String::from).collect::<Vec<_>>())
    );
    assert_eq!(restarted.answers().len(), 1);
    assert_eq!(restarted.questions().len(), 1);
    assert_eq!(restarted.questions()[0].id.as_str(), "Q-1");
    app.ok(&["next"]);
    assert_eq!(std::fs::read_to_string(app.report()).unwrap(), report);
}

/// WFST-STORY-00001-Criterion-7: the tool never renumbers or reuses an ID,
/// also not the ID of a retired, deferred, superseded, or closed item.
#[test]
fn wfst_fr_00202_ids_of_finished_items_are_never_reused() {
    let app = App::new("recorded_no_reuse");
    recorded_plan(&app);
    let task_args = |id: &'static str| -> Vec<&'static str> {
        vec![
            "task",
            "add",
            "--id",
            id,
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
            "--request",
            "Probe-1",
        ]
    };
    app.refused(&task_args("Task-3"), 409);
    for story in ["Story-3", "Story-4"] {
        app.refused(
            &[
                "story",
                "add",
                "--id",
                story,
                "--increment",
                "Inc-1",
                "--request",
                "Probe-1",
            ],
            409,
        );
    }
    for requirement in ["Req-4", "Req-5"] {
        app.refused(
            &[
                "req",
                "status",
                "--id",
                requirement,
                "--status",
                "draft",
                "--request",
                "Probe-1",
            ],
            409,
        );
    }
    // A new finding after a closed one gets the next number, never a closed one's.
    let output = app.change(&[
        "finding",
        "record",
        "--agent",
        "tester",
        "--item",
        "Task-2",
        "--location",
        "src/c.rs, fn third",
        "--text",
        "New",
    ]);
    assert!(output.contains("Finding-3"), "{output}");
    let ids = ids_by_kind(&app.plan());
    assert_eq!(ids[3], ["Finding-1", "Finding-2", "Finding-3"]);
}
