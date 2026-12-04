//! Tester cases for Task-2: recorded items keep their IDs, and a restart reads them back.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`:
//! WFST-FR-00202, with WFST-STORY-00001-Criterion-1 and WFST-STORY-00001-Criterion-7
//! in `devtools/docs/USER_STORIES.md`.
//! The cases complement `tests/recorded_items.rs`:
//! a restart here is a new process of the real binary,
//! read-back values are compared with the values the caller entered, not with an earlier read,
//! and one chain of every command kind checks the IDs after each later command.
//! Each test name starts with the requirement or criterion ID it verifies.
//! All data is synthetic.

mod cli_support;

use std::ffi::OsString;
use std::process::{Command, Output};

use cli_support::{App, approved_plan};
use devtools::model::{StoryPlacement, TaskState};
use devtools::plan::Plan;
use devtools::store;

/// Runs the real binary once, as a fresh process, with `--app` appended.
fn binary(app: &App, args: &[&str]) -> Output {
    let mut all: Vec<OsString> = args.iter().map(OsString::from).collect();
    all.extend(["--app".into(), app.path().into_os_string()]);
    Command::new(env!("CARGO_BIN_EXE_planstatemachine"))
        .args(all)
        .output()
        .unwrap()
}

/// Runs one accepted state-changing command in its own process.
fn binary_change(app: &App, request: &str, args: &[&str]) {
    let mut all = args.to_vec();
    all.extend(["--by", "planner", "--request", request]);
    let output = binary(app, &all);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Runs one read-only command in its own process and returns its standard output.
fn binary_read(app: &App, args: &[&str]) -> String {
    let output = binary(app, args);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

/// The plan as a restarted tool sees it: parsed from the state file alone.
fn plan_from_disk(app: &App) -> Plan {
    store::read(&std::fs::read_to_string(app.state()).unwrap()).unwrap()
}

/// The recorded IDs of stories, tasks, requirements, findings, and increments, in plan order.
fn ids(plan: &Plan) -> [Vec<String>; 5] {
    [
        plan.stories().iter().map(|i| i.id.to_string()).collect(),
        plan.tasks().iter().map(|i| i.id.to_string()).collect(),
        plan.requirements()
            .iter()
            .map(|i| i.id.to_string())
            .collect(),
        plan.findings().iter().map(|i| i.id.to_string()).collect(),
        plan.increment_order()
            .iter()
            .map(|i| i.to_string())
            .collect(),
    ]
}

const MULTI_LINE_ANSWER: &str = "Approve the plan.\nKeep Story-10 before Story-2.";

/// WFST-STORY-00001-Criterion-1 and WFST-FR-00202: each command runs in its own process,
/// so every later command is a restart, and the values read back equal the values entered.
#[test]
fn wfst_story_00001_criterion_1_new_process_reads_back_entered_values() {
    let app = App::new("tester_restart_values");
    let steps: [&[&str]; 11] = [
        &["req", "status", "--id", "PRJ-FR-00007", "--status", "draft"],
        &[
            "req",
            "status",
            "--id",
            "PRJ-FR-00007",
            "--status",
            "approved",
        ],
        &["req", "status", "--id", "PRJ-FR-00003", "--status", "draft"],
        &["story", "add", "--id", "Story-10", "--increment", "MVP"],
        &["story", "add", "--id", "Story-2", "--increment", "Inc-2"],
        &[
            "task",
            "add",
            "--id",
            "Task-010",
            "--story",
            "Story-10",
            "--kind",
            "story",
            "--increment",
            "MVP",
            "--done-when",
            "Criterion-3",
            "--done-when",
            "Criterion-1",
            "--covers",
            "PRJ-FR-00007",
        ],
        &[
            "task",
            "add",
            "--id",
            "Task-9",
            "--story",
            "Story-2",
            "--kind",
            "story",
            "--increment",
            "Inc-2",
            "--done-when",
            "Criterion-1",
            "--covers",
            "PRJ-FR-00007",
        ],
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
            MULTI_LINE_ANSWER,
            "--approves-plan",
        ],
        &["task", "state", "--id", "Task-010", "--to", "in-progress"],
        &[
            "finding",
            "record",
            "--agent",
            "tester",
            "--item",
            "Task-010",
            "--location",
            "src/x.rs, fn load",
            "--text",
            "Path is not checked",
        ],
        &[
            "question",
            "add",
            "--id",
            "Q-7",
            "--item",
            "Story-2",
            "--text",
            "Split Story-2?",
            "--option",
            "yes",
            "--option",
            "no",
            "--default",
            "no",
        ],
    ];
    for (number, step) in steps.iter().enumerate() {
        binary_change(&app, &format!("Restart-{number}"), step);
    }

    let plan = plan_from_disk(&app);
    assert_eq!(
        ids(&plan),
        [
            vec!["Story-10", "Story-2"],
            vec!["Task-010", "Task-9"],
            vec!["PRJ-FR-00007", "PRJ-FR-00003"],
            vec!["Finding-1"],
            vec!["MVP", "Inc-2"],
        ]
        .map(|ids| ids.into_iter().map(String::from).collect::<Vec<_>>())
    );
    let task = &plan.tasks()[0];
    assert_eq!(task.story.as_str(), "Story-10");
    assert_eq!(task.increment.as_str(), "MVP");
    assert_eq!(task.state, TaskState::InProgress);
    let done_when: Vec<&str> = task.definition_of_done.iter().map(|c| c.as_str()).collect();
    assert_eq!(done_when, ["Criterion-3", "Criterion-1"]);
    let covers: Vec<&str> = task.covers.iter().map(|r| r.as_str()).collect();
    assert_eq!(covers, ["PRJ-FR-00007"]);
    assert_eq!(plan.stories()[1].placement, StoryPlacement::Active);
    assert_eq!(
        plan.stories()[1].increment.as_ref().map(|i| i.as_str()),
        Some("Inc-2")
    );
    let finding = &plan.findings()[0];
    assert_eq!(finding.location.as_str(), "src/x.rs, fn load");
    assert_eq!(finding.text.as_str(), "Path is not checked");
    assert_eq!(finding.item_key.as_str(), "Task-010");
    assert!(finding.closed.is_none());
    assert_eq!(plan.answers().len(), 1);
    assert_eq!(plan.answers()[0].answer.as_str(), MULTI_LINE_ANSWER);
    assert!(plan.answers()[0].approves_plan);
    assert_eq!(plan.questions().len(), 1);
    let question = &plan.questions()[0];
    assert_eq!(question.id.as_str(), "Q-7");
    assert_eq!(question.item_key.as_str(), "Story-2");
    assert_eq!(question.text.as_str(), "Split Story-2?");
    let options: Vec<&str> = question.options.iter().map(|o| o.as_str()).collect();
    assert_eq!(options, ["yes", "no"]);
    assert_eq!(question.default.as_str(), "no");

    // Two fresh processes give the same answers and leave the state file byte-identical.
    let state = std::fs::read(app.state()).unwrap();
    let reads: [&[&str]; 6] = [
        &["task", "show", "--id", "Task-010"],
        &["story", "show", "--id", "Story-2"],
        &["answer", "find", "--item", "plan"],
        &["question", "list"],
        &["finding", "list"],
        &["next"],
    ];
    for read in reads {
        let first = binary_read(&app, read);
        let second = binary_read(&app, read);
        assert_eq!(first, second, "{read:?}");
    }
    assert!(binary_read(&app, &["question", "list"]).contains("Q-7"));
    assert!(binary_read(&app, &["task", "show", "--id", "Task-010"]).contains("Task: Task-010"));
    assert_eq!(std::fs::read(app.state()).unwrap(), state);
}

/// WFST-FR-00202 and WFST-STORY-00001-Criterion-7 across one plan's history:
/// after each later command of every kind, every ID recorded so far is still recorded,
/// under the same kind, spelled the same, and in the same order.
#[test]
fn wfst_fr_00202_ids_survive_a_chain_of_every_command_kind() {
    let app = App::new("tester_chain");
    approved_plan(&app);
    let task_add = |id: &'static str, story: &'static str, increment: &'static str| {
        vec![
            "task",
            "add",
            "--id",
            id,
            "--story",
            story,
            "--kind",
            "story",
            "--increment",
            increment,
            "--done-when",
            "Criterion-1",
            "--covers",
            "PRJ-FR-00001",
        ]
    };
    // Each step: arguments, request ID, and whether the tool accepts it.
    let mut steps: Vec<(Vec<&str>, &str, bool)> = vec![
        (
            vec!["req", "status", "--id", "PRJ-FR-00001", "--status", "draft"],
            "C-1",
            true,
        ),
        (
            vec![
                "req",
                "status",
                "--id",
                "PRJ-FR-00001",
                "--status",
                "approved",
            ],
            "C-2",
            true,
        ),
        (
            vec![
                "story",
                "add",
                "--id",
                "PRJ-STORY-00010",
                "--increment",
                "Inc-1",
            ],
            "C-3",
            true,
        ),
        (
            vec![
                "story",
                "add",
                "--id",
                "PRJ-STORY-00002",
                "--increment",
                "Inc-2",
            ],
            "C-4",
            true,
        ),
        (
            task_add("Task-010", "PRJ-STORY-00010", "Inc-1"),
            "C-5",
            true,
        ),
        (task_add("Task-9", "PRJ-STORY-00002", "Inc-2"), "C-6", true),
        (
            vec![
                "finding",
                "record",
                "--agent",
                "tester",
                "--item",
                "Task-010",
                "--location",
                "src/a.rs, fn a",
                "--text",
                "First",
            ],
            "C-7",
            true,
        ),
        (
            vec![
                "task",
                "update",
                "--id",
                "Task-010",
                "--done-when",
                "Criterion-2",
            ],
            "C-8",
            true,
        ),
        (
            vec!["task", "state", "--id", "Task-010", "--to", "in-progress"],
            "C-9",
            true,
        ),
        (
            vec!["story", "defer", "--id", "PRJ-STORY-00002"],
            "C-10",
            true,
        ),
        (
            vec![
                "story",
                "bring-back",
                "--id",
                "PRJ-STORY-00002",
                "--increment",
                "Inc-2",
            ],
            "C-11",
            true,
        ),
        (
            vec![
                "question",
                "add",
                "--id",
                "Q-1",
                "--item",
                "Task-010",
                "--text",
                "Go on?",
                "--option",
                "yes",
                "--default",
                "yes",
            ],
            "C-12",
            true,
        ),
        (
            vec![
                "answer",
                "record",
                "--item",
                "Task-010",
                "--agent",
                "orchestrator",
                "--question",
                "Go on?",
                "--answer",
                "yes",
                "--question-id",
                "Q-1",
            ],
            "C-13",
            true,
        ),
        (
            vec!["finding", "close", "--id", "Finding-1", "--reason", "Fixed"],
            "C-14",
            true,
        ),
        (
            vec![
                "finding",
                "record",
                "--agent",
                "tester",
                "--item",
                "Task-010",
                "--location",
                "src/b.rs, fn b",
                "--text",
                "Second",
            ],
            "C-15",
            true,
        ),
        (
            vec!["finding", "reopen", "--id", "Finding-1", "--reason", "Back"],
            "C-16",
            true,
        ),
        (
            vec!["task", "state", "--id", "Task-1", "--to", "in-progress"],
            "C-17",
            true,
        ),
        (
            vec!["task", "state", "--id", "Task-1", "--to", "verified"],
            "C-18",
            true,
        ),
        (
            vec!["task", "state", "--id", "Task-1", "--to", "done"],
            "C-19",
            true,
        ),
        (
            vec![
                "acceptance",
                "record",
                "--story",
                "Story-1",
                "--result",
                "passed",
                "--test-file",
                "tests/a.rs",
            ],
            "C-20",
            true,
        ),
        (
            vec!["story", "reopen", "--id", "Story-1", "--recheck", "Req-1"],
            "C-21",
            true,
        ),
        (
            vec!["story", "retire", "--id", "PRJ-STORY-00002"],
            "C-22",
            true,
        ),
        (
            vec!["req", "status", "--id", "Req-2", "--status", "draft"],
            "C-23",
            true,
        ),
        (
            vec!["req", "status", "--id", "Req-2", "--status", "retired"],
            "C-24",
            true,
        ),
        // A replay of an earlier request applies nothing again.
        (
            vec![
                "story",
                "add",
                "--id",
                "PRJ-STORY-00010",
                "--increment",
                "Inc-1",
            ],
            "C-3",
            true,
        ),
        // Refused commands.
        (
            vec![
                "story",
                "add",
                "--id",
                "PRJ-STORY-00010",
                "--increment",
                "Inc-1",
            ],
            "C-25",
            false,
        ),
        (
            task_add("Task-9", "PRJ-STORY-00010", "Inc-1"),
            "C-26",
            false,
        ),
        (
            vec!["req", "status", "--id", "Req-2", "--status", "draft"],
            "C-27",
            false,
        ),
    ];
    let mut seen = ids(&app.plan());
    for (args, request, accepted) in steps.drain(..) {
        let mut all = args.clone();
        all.extend(["--request", request]);
        if accepted {
            app.ok(&all);
        } else {
            app.refused(&all, 409);
        }
        for read in [&["next"][..], &["report"], &["finding", "list"]] {
            app.ok(read);
        }
        let now = ids(&app.plan());
        for (kind, (old, new)) in seen.iter().zip(&now).enumerate() {
            assert!(
                new.starts_with(old),
                "{args:?}: kind {kind} was {old:?}, is now {new:?}"
            );
        }
        seen = now;
    }
    assert_eq!(
        seen,
        [
            vec!["Story-1", "PRJ-STORY-00010", "PRJ-STORY-00002"],
            vec!["Task-1", "Task-010", "Task-9"],
            vec!["Req-1", "PRJ-FR-00001", "Req-2"],
            vec!["Finding-1", "Finding-2"],
            vec!["Inc-1", "Inc-2"],
        ]
        .map(|ids| ids.into_iter().map(String::from).collect::<Vec<_>>())
    );
}

/// WFST-STORY-00001-Criterion-7: an ID is never reused by an item of another kind,
/// also when the item that holds it is finished.
#[test]
fn wfst_story_00001_criterion_7_ids_are_not_reused_across_kinds() {
    let app = App::new("tester_cross_kind");
    approved_plan(&app);
    app.change(&["story", "add", "--id", "Story-2", "--increment", "Inc-1"]);
    app.change(&["story", "retire", "--id", "Story-2"]);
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
        "--done-when",
        "Criterion-1",
        "--covers",
        "Req-1",
    ]);
    app.change(&["task", "state", "--id", "Task-2", "--to", "retired"]);
    let before = app.plan();
    let task_with = |id: &'static str| {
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
            "X-1",
        ]
    };
    for taken in ["Task-1", "Task-2", "Req-1"] {
        app.refused(
            &[
                "story",
                "add",
                "--id",
                taken,
                "--increment",
                "Inc-1",
                "--request",
                "X-1",
            ],
            409,
        );
    }
    for taken in ["Story-1", "Story-2", "Req-1"] {
        app.refused(&task_with(taken), 409);
    }
    for taken in ["Story-1", "Story-2", "Task-1", "Task-2"] {
        app.refused(
            &[
                "req",
                "status",
                "--id",
                taken,
                "--status",
                "draft",
                "--request",
                "X-1",
            ],
            409,
        );
    }
    assert_eq!(app.plan(), before);
}

/// WFST-STORY-00001-Criterion-7: finding numbers continue after a restart
/// and never fill a gap or reuse the number of a closed finding.
#[test]
fn wfst_story_00001_criterion_7_finding_numbers_continue_across_processes() {
    let app = App::new("tester_finding_numbers");
    approved_plan(&app);
    for (number, text) in ["One", "Two", "Three"].into_iter().enumerate() {
        binary_change(
            &app,
            &format!("F-{number}"),
            &[
                "finding",
                "record",
                "--agent",
                "tester",
                "--item",
                "Task-1",
                "--location",
                &format!("src/{number}.rs, fn f"),
                "--text",
                text,
            ],
        );
        if number < 2 {
            binary_change(
                &app,
                &format!("Close-{number}"),
                &[
                    "finding",
                    "close",
                    "--id",
                    &format!("Finding-{}", number + 1),
                    "--reason",
                    "Fixed",
                ],
            );
        }
    }
    let plan = plan_from_disk(&app);
    let found: Vec<(&str, &str)> = plan
        .findings()
        .iter()
        .map(|f| (f.id.as_str(), f.text.as_str()))
        .collect();
    assert_eq!(
        found,
        [
            ("Finding-1", "One"),
            ("Finding-2", "Two"),
            ("Finding-3", "Three")
        ]
    );
}

/// WFST-FR-00202 security: hostile IDs and text are refused or stored as data,
/// and cannot forge, rename, or drop a recorded item.
#[test]
fn wfst_fr_00202_hostile_input_cannot_change_recorded_items() {
    let app = App::new("tester_hostile");
    approved_plan(&app);
    let before = app.plan();
    for hostile in [
        "../Story-1",
        "Story-1/../Task-1",
        "Story-1;rm -rf x",
        "Story-1$(id)",
        "Story-1\tid=Task-1",
        "Story-1\nstory\tid=Story-9",
        "<script>x</script>",
        "Story-1' OR '1'='1",
        "",
    ] {
        app.refused(
            &[
                "story",
                "add",
                "--id",
                hostile,
                "--increment",
                "Inc-1",
                "--request",
                "H-1",
            ],
            400,
        );
    }
    assert_eq!(app.plan(), before);
    // Text that looks like an escaped record stays the text of one finding.
    let forged = "x\\nstory\\tid=Story-9\\tincrement=Inc-1";
    app.change(&[
        "finding",
        "record",
        "--agent",
        "tester",
        "--item",
        "Task-1",
        "--location",
        "src/a.rs, fn a",
        "--text",
        forged,
    ]);
    let after = plan_from_disk(&app);
    let [stories, tasks, requirements, findings, increments] = ids(&after);
    let [old_stories, old_tasks, old_requirements, _, old_increments] = ids(&before);
    assert_eq!(
        (stories, tasks, requirements, increments),
        (old_stories, old_tasks, old_requirements, old_increments)
    );
    assert_eq!(findings, ["Finding-1"]);
    assert_eq!(after.findings()[0].text.as_str(), forged);
}
