//! Recorded answers stay unchanged in the state file through every later command.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`:
//! WFST-FR-00203, with WFST-STORY-00005-Criterion-5 in `devtools/docs/USER_STORIES.md`.
//! Each case builds the same plan through the command line entry point, runs one later
//! command on a later date, and compares the answer records of the state file
//! with the records before the command.
//! Each test name starts with the requirement ID it verifies.
//! All data is synthetic.

mod cli_support;

use std::ffi::OsString;

use cli_support::{App, CHANGE_COMMANDS, approved_plan};
use devtools::cli::{Outcome, run};
use devtools::plan::Plan;

/// The date of every later command, after the date of the recorded answers,
/// so that a rewritten answer date shows as a difference.
const LATER: &str = "2026-12-01";

/// An answer text with a line feed and every character the state file escapes.
const MULTI_LINE_ANSWER: &str = "Keep Story-2.\nSecond line: a=b, c\\d | # * `e`.";

/// Records one answer with an explicit request ID, so that a case can replay it.
fn record_answer(app: &App, request: &str, fields: &[&str]) {
    let mut args = vec!["answer", "record"];
    args.extend_from_slice(fields);
    args.extend(["--request", request]);
    app.ok(&args);
}

/// Builds a plan with answers about every kind of item key:
/// - Answer-1 approves the plan;
/// - Answer-2 settles Q-1 about Story-2, with a text of two lines;
/// - Answer-3 is about the draft requirement Req-2, from the architect;
/// - Answer-4 is about Task-2;
/// - Answer-5 is about the deferred Story-3.
///
/// The plan also holds the pending question Q-2 about Task-2,
/// Finding-1 open, and Finding-2 closed.
fn answered_plan(app: &App) {
    approved_plan(app);
    app.change(&["req", "status", "--id", "Req-2", "--status", "draft"]);
    app.change(&["req", "status", "--id", "Req-3", "--status", "draft"]);
    app.change(&["req", "status", "--id", "Req-3", "--status", "approved"]);
    app.change(&["story", "add", "--id", "Story-2", "--increment", "Inc-1"]);
    app.change(&["story", "add", "--id", "Story-3", "--increment", "Inc-2"]);
    app.change(&["story", "defer", "--id", "Story-3"]);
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
        "--covers",
        "Req-3",
    ]);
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
    for (question, item) in [("Q-1", "Story-2"), ("Q-2", "Task-2")] {
        app.change(&[
            "question",
            "add",
            "--id",
            question,
            "--item",
            item,
            "--text",
            "Keep the item?",
            "--option",
            "yes",
            "--option",
            "no",
            "--default",
            "yes",
        ]);
    }
    record_answer(
        app,
        "Answer-2",
        &[
            "--item",
            "Story-2",
            "--agent",
            "orchestrator",
            "--question",
            "Keep the item?",
            "--answer",
            MULTI_LINE_ANSWER,
            "--question-id",
            "Q-1",
        ],
    );
    for (request, item, agent) in [
        ("Answer-3", "Req-2", "architect"),
        ("Answer-4", "Task-2", "developer"),
        ("Answer-5", "Story-3", "planner"),
    ] {
        record_answer(
            app,
            request,
            &[
                "--item",
                item,
                "--agent",
                agent,
                "--question",
                "Is the item still needed?",
                "--answer",
                "Yes, keep the item.",
            ],
        );
    }
}

/// Runs one command on the later date, with `--app` appended.
/// A state-changing command gets `--by planner` and the given request ID.
fn later(app: &App, args: &[&str], request: &str) -> Outcome {
    let mut all: Vec<OsString> = args.iter().map(OsString::from).collect();
    let words: Vec<&str> = args
        .iter()
        .copied()
        .take_while(|arg| !arg.starts_with("--"))
        .collect();
    if CHANGE_COMMANDS.contains(&words.join(" ").as_str()) && !args.contains(&"--request") {
        all.extend([
            "--request".into(),
            request.into(),
            "--by".into(),
            "planner".into(),
        ]);
    }
    all.extend(["--app".into(), app.path().into_os_string()]);
    run(&all, LATER)
}

/// The commands that take Task-1 to done, so that Story-1 is ready for acceptance.
const TASK_1_DONE: [&[&str]; 3] = [
    &["task", "state", "--id", "Task-1", "--to", "in-progress"],
    &["task", "state", "--id", "Task-1", "--to", "verified"],
    &["task", "state", "--id", "Task-1", "--to", "done"],
];

const STORY_1_PASSED: &[&str] = &[
    "acceptance",
    "record",
    "--story",
    "Story-1",
    "--result",
    "passed",
    "--test-file",
    "tests/a.rs",
];

const STORY_1_FAILED: &[&str] = &[
    "acceptance",
    "record",
    "--story",
    "Story-1",
    "--result",
    "failed",
    "--test-file",
    "tests/a.rs",
];

/// One accepted later command, with the commands that prepare for it
/// and the number of answers the command adds.
struct Case {
    name: &'static str,
    setup: Vec<&'static [&'static str]>,
    command: &'static [&'static str],
    added_answers: usize,
}

fn case(name: &'static str, command: &'static [&'static str]) -> Case {
    Case {
        name,
        setup: Vec::new(),
        command,
        added_answers: 0,
    }
}

/// Task-1 done, then the given acceptance results for Story-1.
fn task_1_done_then(results: &[&'static [&'static str]]) -> Vec<&'static [&'static str]> {
    let mut setup = TASK_1_DONE.to_vec();
    setup.extend_from_slice(results);
    setup
}

/// At least one case for each kind of state-changing command of WFST-AR-00093,
/// and one for each command that changes the item an answer is about.
fn change_cases() -> Vec<Case> {
    vec![
        case(
            "story add",
            &["story", "add", "--id", "Story-5", "--increment", "Inc-2"],
        ),
        // Deferral also retires Task-2, which Answer-4 is about.
        case("story defer", &["story", "defer", "--id", "Story-2"]),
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
        ),
        case("story retire", &["story", "retire", "--id", "Story-2"]),
        Case {
            name: "story reopen",
            setup: task_1_done_then(&[STORY_1_PASSED]),
            command: &["story", "reopen", "--id", "Story-1", "--recheck", "Req-1"],
            added_answers: 0,
        },
        case(
            "task add",
            &[
                "task",
                "add",
                "--id",
                "Task-4",
                "--story",
                "Story-2",
                "--kind",
                "story",
                "--increment",
                "Inc-1",
                "--done-when",
                "Criterion-2",
                "--covers",
                "Req-3",
            ],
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
        ),
        case(
            "task state",
            &["task", "state", "--id", "Task-2", "--to", "retired"],
        ),
        Case {
            name: "acceptance record passed",
            setup: TASK_1_DONE.to_vec(),
            command: STORY_1_PASSED,
            added_answers: 0,
        },
        // The third failure asks the failed acceptance question about Story-1.
        Case {
            name: "acceptance record failed",
            setup: task_1_done_then(&[STORY_1_FAILED, STORY_1_FAILED]),
            command: STORY_1_FAILED,
            added_answers: 0,
        },
        case(
            "question add",
            &[
                "question",
                "add",
                "--id",
                "Q-3",
                "--item",
                "Story-1",
                "--text",
                "Split Story-1?",
                "--option",
                "yes",
                "--default",
                "yes",
            ],
        ),
        Case {
            name: "answer record to a pending question",
            setup: Vec::new(),
            command: &[
                "answer",
                "record",
                "--item",
                "Task-2",
                "--agent",
                "orchestrator",
                "--question",
                "Keep the item?",
                "--answer",
                "No.",
                "--question-id",
                "Q-2",
            ],
            added_answers: 1,
        },
        // An answer to the failed acceptance question resets the failed passes.
        Case {
            name: "answer record to the failed acceptance question",
            setup: task_1_done_then(&[STORY_1_FAILED, STORY_1_FAILED, STORY_1_FAILED]),
            command: &[
                "answer",
                "record",
                "--item",
                "Story-1",
                "--agent",
                "orchestrator",
                "--question",
                "How should work continue?",
                "--answer",
                "Continue.",
            ],
            added_answers: 1,
        },
        Case {
            name: "answer record approving the plan again",
            setup: Vec::new(),
            command: &[
                "answer",
                "record",
                "--item",
                "plan",
                "--agent",
                "orchestrator",
                "--question",
                "Approve the plan?",
                "--answer",
                "Yes, again.",
                "--approves-plan",
            ],
            added_answers: 1,
        },
        case(
            "req status approved",
            &["req", "status", "--id", "Req-2", "--status", "approved"],
        ),
        case(
            "req status retired",
            &["req", "status", "--id", "Req-2", "--status", "retired"],
        ),
        case(
            "req status superseded",
            &[
                "req",
                "status",
                "--id",
                "Req-3",
                "--status",
                "superseded",
                "--replaced-by",
                "Req-1",
            ],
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
        ),
        case(
            "finding close",
            &["finding", "close", "--id", "Finding-1", "--reason", "Fixed"],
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
        ),
        // A replay of the request that recorded Answer-2 adds no second copy.
        case(
            "answer record replayed",
            &[
                "answer",
                "record",
                "--item",
                "Story-2",
                "--agent",
                "orchestrator",
                "--question",
                "Keep the item?",
                "--answer",
                MULTI_LINE_ANSWER,
                "--question-id",
                "Q-1",
                "--request",
                "Answer-2",
                "--by",
                "planner",
            ],
        ),
    ]
}

/// Read-only commands of WFST-AR-00116 that name an application.
const READ_COMMANDS: [&[&str]; 12] = [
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
    &["task", "show", "--id", "Task-2"],
    &["story", "show", "--id", "Story-2"],
    &["answer", "find", "--item", "plan"],
    &["answer", "find", "--item", "Story-2"],
    &["answer", "find", "--item", "Req-2"],
    &["answer", "find", "--item", "Task-9"],
];

/// Refused later commands, among them each refused kind of answer record.
const REFUSED_COMMANDS: [(&[&str], u16); 7] = [
    (&["import", "--file", "plan.md"], 409),
    // Q-1 is answered already.
    (
        &[
            "answer",
            "record",
            "--item",
            "Story-2",
            "--agent",
            "orchestrator",
            "--question",
            "Keep the item?",
            "--answer",
            "No.",
            "--question-id",
            "Q-1",
        ],
        404,
    ),
    (
        &[
            "answer",
            "record",
            "--item",
            "Story-2",
            "--agent",
            "orchestrator",
            "--question",
            "Keep the item?",
            "--answer",
            "No.",
            "--question-id",
            "Q-9",
        ],
        404,
    ),
    // Q-2 is about Task-2, not Story-2.
    (
        &[
            "answer",
            "record",
            "--item",
            "Story-2",
            "--agent",
            "orchestrator",
            "--question",
            "Keep the item?",
            "--answer",
            "No.",
            "--question-id",
            "Q-2",
        ],
        409,
    ),
    (
        &[
            "answer",
            "record",
            "--item",
            "Story-2",
            "--agent",
            "orchestrator",
            "--question",
            "Approve the plan?",
            "--answer",
            "Yes.",
            "--approves-plan",
        ],
        400,
    ),
    // The request ID of Answer-2 with a different answer text.
    (
        &[
            "answer",
            "record",
            "--item",
            "Story-2",
            "--agent",
            "orchestrator",
            "--question",
            "Keep the item?",
            "--answer",
            "Changed.",
            "--question-id",
            "Q-1",
            "--request",
            "Answer-2",
            "--by",
            "planner",
        ],
        409,
    ),
    (&["story", "retire", "--id", "Story-9"], 404),
];

/// The values a caller enters for one answer:
/// item key, agent, question ID, approval marker, question, and answer text.
type EnteredAnswer<'a> = (&'a str, &'a str, Option<&'a str>, bool, &'a str, &'a str);

/// The answer records of the state file, one line each, in file order.
fn answer_records(state: &str) -> Vec<String> {
    state
        .lines()
        .filter(|line| line.starts_with("answer\t"))
        .map(str::to_owned)
        .collect()
}

/// Checks WFST-FR-00203 for one command:
/// every answer record of the state file before the command is still there,
/// byte for byte and in the same place,
/// and the command added exactly `added` answers after them.
fn assert_answers_kept(before: (&str, &Plan), after: (&str, &Plan), added: usize, context: &str) {
    let (old_records, new_records) = (answer_records(before.0), answer_records(after.0));
    assert!(
        new_records.starts_with(&old_records),
        "{context}: answer records were\n{old_records:#?}\nare now\n{new_records:#?}"
    );
    assert_eq!(
        new_records.len(),
        old_records.len() + added,
        "{context}: {new_records:#?}"
    );
    assert!(
        after.1.answers().starts_with(before.1.answers()),
        "{context}: answers were {:#?}, are now {:#?}",
        before.1.answers(),
        after.1.answers()
    );
    assert_eq!(after.1.answers().len(), new_records.len(), "{context}");
}

#[test]
fn wfst_fr_00203_every_change_command_keeps_every_recorded_answer() {
    for case in change_cases() {
        let app = App::new(&format!("answers_{}", case.name.replace(' ', "_")));
        answered_plan(&app);
        for setup in &case.setup {
            app.change(setup);
        }
        let (before_text, before) = (app.state_text(), app.plan());
        let outcome = later(&app, case.command, "Later-1");
        assert_eq!(outcome.exit, 0, "{}: {}", case.name, outcome.stderr);
        let (after_text, after) = (app.state_text(), app.plan());
        assert_answers_kept(
            (&before_text, &before),
            (&after_text, &after),
            case.added_answers,
            case.name,
        );
    }
}

#[test]
fn wfst_fr_00203_new_answer_takes_the_later_date_and_earlier_answers_keep_theirs() {
    let app = App::new("answers_dates");
    answered_plan(&app);
    let before = app.plan();
    let outcome = later(
        &app,
        &[
            "answer",
            "record",
            "--item",
            "Task-2",
            "--agent",
            "orchestrator",
            "--question",
            "Keep the item?",
            "--answer",
            "No.",
            "--question-id",
            "Q-2",
        ],
        "Later-1",
    );
    assert_eq!(outcome.exit, 0, "{}", outcome.stderr);
    let dates: Vec<String> = app
        .plan()
        .answers()
        .iter()
        .map(|answer| answer.date.as_str().to_owned())
        .collect();
    let mut expected = vec![cli_support::TODAY; before.answers().len()];
    expected.push(LATER);
    assert_eq!(dates, expected);
}

#[test]
fn wfst_fr_00203_read_commands_leave_every_recorded_answer_unchanged() {
    let app = App::new("answers_read");
    answered_plan(&app);
    let state = app.state_text();
    for command in READ_COMMANDS {
        let outcome = later(&app, command, "Unused-1");
        assert_eq!(outcome.exit, 0, "{command:?}: {}", outcome.stderr);
        assert_eq!(app.state_text(), state, "{command:?}");
    }
    // `help` and `version` name no application and read no state file.
    for command in [["help"], ["version"]] {
        let args: Vec<OsString> = command.iter().map(OsString::from).collect();
        assert_eq!(run(&args, LATER).exit, 0, "{command:?}");
        assert_eq!(app.state_text(), state, "{command:?}");
    }
}

#[test]
fn wfst_fr_00203_refused_commands_leave_every_recorded_answer_unchanged() {
    let app = App::new("answers_refused");
    answered_plan(&app);
    let plan_file = app.root.join("plan.md");
    std::fs::write(&plan_file, "").unwrap();
    let plan_arg = plan_file.display().to_string();
    let state = app.state_text();
    for (command, status) in REFUSED_COMMANDS {
        let args: Vec<&str> = command
            .iter()
            .map(|arg| {
                if *arg == "plan.md" {
                    plan_arg.as_str()
                } else {
                    arg
                }
            })
            .collect();
        let outcome = later(&app, &args, "Refused-1");
        cli_support::assert_refusal(&outcome, status, command);
        assert_eq!(app.state_text(), state, "{command:?}");
    }
}

/// WFST-STORY-00005-Criterion-5: after a chain of later change commands,
/// `answer find` still returns each recorded answer as it was entered, so the answers
/// form an audit trail.
#[test]
fn wfst_fr_00203_answer_find_returns_every_answer_unchanged_after_a_chain_of_commands() {
    let app = App::new("answers_chain");
    answered_plan(&app);
    let items = ["plan", "Story-2", "Req-2", "Task-2", "Story-3"];
    let find = |item: &str| {
        let outcome = later(&app, &["answer", "find", "--item", item], "Unused-1");
        assert_eq!(outcome.exit, 0, "{item}: {}", outcome.stderr);
        outcome.stdout
    };
    let found: Vec<String> = items.iter().map(|item| find(item)).collect();
    let mut request = 0;
    for case in change_cases()
        .into_iter()
        .filter(|case| case.setup.is_empty() && case.added_answers == 0)
    {
        let (before_text, before) = (app.state_text(), app.plan());
        request += 1;
        let outcome = later(&app, case.command, &format!("Chain-{request}"));
        // In a chain, a command can find its item already changed by an earlier one,
        // for example a retired Story-2; only an accepted command needs the check.
        if outcome.exit == 0 {
            let (after_text, after) = (app.state_text(), app.plan());
            assert_answers_kept((&before_text, &before), (&after_text, &after), 0, case.name);
        } else {
            assert_eq!(outcome.exit, 4, "{}: {}", case.name, outcome.stderr);
            assert_eq!(app.state_text(), before_text, "{}", case.name);
        }
    }
    for (item, expected) in items.iter().zip(&found) {
        assert_eq!(&find(item), expected, "{item}");
    }
    let answers = app.plan().answers().to_vec();
    let entered: Vec<EnteredAnswer> = answers
        .iter()
        .map(|answer| {
            (
                answer.item_key.as_str(),
                answer.agent.as_str(),
                answer.question_id.as_ref().map(|id| id.as_str()),
                answer.approves_plan,
                answer.question.as_str(),
                answer.answer.as_str(),
            )
        })
        .collect();
    let keep = "Is the item still needed?";
    let yes = "Yes, keep the item.";
    assert_eq!(
        entered,
        [
            (
                "plan",
                "orchestrator",
                None,
                true,
                "Approve the plan?",
                "Yes."
            ),
            (
                "Story-2",
                "orchestrator",
                Some("Q-1"),
                false,
                "Keep the item?",
                MULTI_LINE_ANSWER
            ),
            ("Req-2", "architect", None, false, keep, yes),
            ("Task-2", "developer", None, false, keep, yes),
            ("Story-3", "planner", None, false, keep, yes),
        ]
    );
    assert!(
        answers
            .iter()
            .all(|answer| answer.date.as_str() == cli_support::TODAY)
    );
}
