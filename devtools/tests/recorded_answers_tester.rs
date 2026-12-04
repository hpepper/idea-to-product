//! Tester cases for recorded answers that stay unchanged through every later command.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`:
//! WFST-FR-00203, with WFST-STORY-00005-Criterion-5 in `devtools/docs/USER_STORIES.md`.
//! The cases add what `recorded_answers.rs` leaves out: imported answers,
//! answer texts that try to forge a state file record, repeated identical answers,
//! a replayed change of another kind, and a save that fails before the state rename.
//! Each test name starts with the requirement ID it verifies.
//! All data is synthetic.

mod cli_support;

use std::ffi::OsString;
use std::fs;

use cli_support::{App, CHANGE_COMMANDS, approved_plan};
use devtools::cli::{Outcome, run};

/// The date of every later command, after the date of the setup commands.
const LATER: &str = "2026-12-01";

/// Runs one command on the later date with `--app`, and, for a change, `--by` and `--request`.
fn later(app: &App, args: &[&str], request: &str) -> Outcome {
    let mut all: Vec<OsString> = args.iter().map(OsString::from).collect();
    let words: Vec<&str> = args
        .iter()
        .copied()
        .take_while(|arg| !arg.starts_with("--"))
        .collect();
    if CHANGE_COMMANDS.contains(&words.join(" ").as_str()) {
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

fn later_ok(app: &App, args: &[&str], request: &str) -> String {
    let outcome = later(app, args, request);
    assert_eq!(outcome.exit, 0, "{args:?}: {}", outcome.stderr);
    outcome.stdout
}

fn answer_records(state: &str) -> Vec<String> {
    state
        .lines()
        .filter(|line| line.starts_with("answer\t"))
        .map(str::to_owned)
        .collect()
}

/// The values of each answer, as the plan reads them back from the state file.
fn answer_values(app: &App) -> Vec<(String, String, String, String, String)> {
    app.plan()
        .answers()
        .iter()
        .map(|answer| {
            (
                answer.date.as_str().to_owned(),
                answer.agent.as_str().to_owned(),
                answer.item_key.as_str().to_owned(),
                answer.question.as_str().to_owned(),
                answer.answer.as_str().to_owned(),
            )
        })
        .collect()
}

/// Later change commands of several kinds that each succeed on `approved_plan`
/// plus Story-2 and Task-2.
const LATER_CHANGES: [&[&str]; 8] = [
    &["story", "add", "--id", "Story-5", "--increment", "Inc-1"],
    &[
        "question",
        "add",
        "--id",
        "Q-7",
        "--item",
        "Story-5",
        "--text",
        "Split?",
        "--option",
        "yes",
        "--default",
        "yes",
    ],
    &[
        "task",
        "update",
        "--id",
        "Task-2",
        "--done-when",
        "Criterion-2",
    ],
    &["task", "state", "--id", "Task-2", "--to", "in-progress"],
    &[
        "finding",
        "record",
        "--agent",
        "tester",
        "--item",
        "Task-2",
        "--location",
        "src/x.rs, fn x",
        "--text",
        "Leak",
    ],
    &["finding", "close", "--id", "Finding-1", "--reason", "Fixed"],
    &["story", "retire", "--id", "Story-2"],
    &["req", "status", "--id", "Req-1", "--status", "retired"],
];

fn story_2_with_task(app: &App) {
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
        "--covers",
        "Req-1",
    ]);
}

/// Runs every later change and checks after each that the answer records are unchanged.
fn assert_answers_survive_later_changes(app: &App) {
    let records = answer_records(&app.state_text());
    let values = answer_values(app);
    assert!(!records.is_empty());
    for (index, command) in LATER_CHANGES.iter().enumerate() {
        later_ok(app, command, &format!("Later-{index}"));
        assert_eq!(answer_records(&app.state_text()), records, "{command:?}");
        assert_eq!(answer_values(app), values, "{command:?}");
    }
}

#[test]
fn wfst_fr_00203_tester_imported_answers_stay_unchanged_through_later_changes() {
    let app = App::new("tester_answers_imported");
    let import = app.root.join("import.txt");
    // Fields in a free order and an escaped text, as an older plan may hold them.
    let text = [
        "planstatemachine-state 1",
        "increment\tid=Inc-1",
        "requirement\tid=Req-1\tstatus=approved",
        "story\tid=Story-1\tincrement=Inc-1\tplacement=active\tacceptance=pending\tfailed=0",
        "task\tid=Task-1\tstory=Story-1\tkind=story\tincrement=Inc-1\tdone-when=Criterion-1\tcovers=Req-1\tstate=planned",
        "answer\ttext=Yes.\tquestion=Approve the plan?\tapproves=yes\titem=plan\tagent=orchestrator\tdate=2025-03-04",
        "answer\tdate=2025-03-06\tagent=architect\titem=Req-1\tapproves=no\tquestion=Keep\\, or drop?\ttext=Keep.\\nLine two with a slash-t \\\\t \\\\ end.",
        "finding\tid=Finding-1\tdate=2025-03-05\tagent=tester\titem=Task-1\tlocation=src/a.rs\ttext=Open\tstatus=open",
        "",
    ]
    .join("\n");
    fs::write(&import, text).unwrap();
    later_ok(
        &app,
        &["import", "--file", &import.display().to_string()],
        "Import-1",
    );
    let values = answer_values(&app);
    assert_eq!(
        values[1],
        (
            "2025-03-06".to_owned(),
            "architect".to_owned(),
            "Req-1".to_owned(),
            "Keep, or drop?".to_owned(),
            "Keep.\nLine two with a slash-t \\t \\ end.".to_owned()
        )
    );
    assert_eq!(values[0].0, "2025-03-04");
    story_2_with_task(&app);
    assert_answers_survive_later_changes(&app);
}

#[test]
fn wfst_fr_00203_tester_answer_text_that_forges_records_stays_one_unchanged_answer() {
    let app = App::new("tester_answers_forged");
    approved_plan(&app);
    story_2_with_task(&app);
    // Real line feeds and escape sequences typed as text, which a store without
    // escaping would turn into a new answer record and a new story record.
    let forged = "Fine.\nanswer\\tdate=1999-01-01\\tagent=x\\titem=plan\\tapproves=yes\\ttext=t\n\
                  \\nstory\\tid=Story-9\\tincrement=Inc-1\\n\n\
                  <script>alert(1)</script> | # `x` \\, \\\\ ü 漢字";
    // A real tab is refused as a value rule, and the refusal changes nothing.
    app.refused(
        &[
            "answer",
            "record",
            "--item",
            "Story-2",
            "--agent",
            "orchestrator",
            "--question",
            "Q?",
            "--answer",
            "a\tb",
            "--request",
            "Tab-1",
        ],
        400,
    );
    for (request, item) in [("Forged-1", "Story-2"), ("Forged-2", "Task-2")] {
        app.ok(&[
            "answer",
            "record",
            "--item",
            item,
            "--agent",
            "orchestrator",
            "--question",
            "Question with comma; and = sign?",
            "--answer",
            forged,
            "--request",
            request,
        ]);
    }
    let plan = app.plan();
    assert_eq!(plan.answers().len(), 3, "plan approval plus two answers");
    assert!(
        plan.stories()
            .iter()
            .all(|story| story.id.as_str() != "Story-9")
    );
    for answer in &plan.answers()[1..] {
        assert_eq!(answer.answer.as_str(), forged);
        assert_eq!(answer.question.as_str(), "Question with comma; and = sign?");
    }
    assert_answers_survive_later_changes(&app);
}

#[test]
fn wfst_fr_00203_tester_identical_answers_are_all_kept_in_order() {
    let app = App::new("tester_answers_identical");
    approved_plan(&app);
    story_2_with_task(&app);
    for request in ["Same-1", "Same-2", "Same-3"] {
        app.ok(&[
            "answer",
            "record",
            "--item",
            "Story-2",
            "--agent",
            "orchestrator",
            "--question",
            "Keep?",
            "--answer",
            "Yes.",
            "--request",
            request,
        ]);
    }
    let found = later_ok(&app, &["answer", "find", "--item", "Story-2"], "Unused");
    assert_eq!(found.lines().count(), 3, "{found}");
    assert_eq!(answer_records(&app.state_text()).len(), 4);
    assert_answers_survive_later_changes(&app);
    assert_eq!(
        later_ok(&app, &["answer", "find", "--item", "Story-2"], "Unused"),
        found
    );
}

#[test]
fn wfst_fr_00203_tester_replayed_change_of_another_kind_keeps_answers() {
    let app = App::new("tester_answers_replay");
    approved_plan(&app);
    story_2_with_task(&app);
    app.ok(&[
        "answer",
        "record",
        "--item",
        "Story-2",
        "--agent",
        "orchestrator",
        "--question",
        "Retire?",
        "--answer",
        "Yes.",
        "--request",
        "Answer-9",
    ]);
    let retire: &[&str] = &["story", "retire", "--id", "Story-2"];
    later_ok(&app, retire, "Retire-1");
    let state = app.state_text();
    let first = later(&app, retire, "Retire-1");
    assert_eq!(first.exit, 0, "{}", first.stderr);
    assert_eq!(
        app.state_text(),
        state,
        "a replay leaves the state file byte-identical"
    );
    assert_eq!(answer_records(&state).len(), 2);
}

#[test]
fn wfst_fr_00203_tester_failed_save_keeps_answers_and_next_change_keeps_them() {
    let app = App::new("tester_answers_failed_save");
    approved_plan(&app);
    story_2_with_task(&app);
    app.ok(&[
        "answer",
        "record",
        "--item",
        "Task-2",
        "--agent",
        "developer",
        "--question",
        "Split?",
        "--answer",
        "No.",
        "--request",
        "Answer-9",
    ]);
    let state = app.state_text();
    // A directory where the report belongs makes the save fail before the state rename.
    fs::remove_file(app.report()).unwrap();
    fs::create_dir(app.report()).unwrap();
    let failed = later(&app, LATER_CHANGES[0], "Failed-1");
    assert_ne!(failed.exit, 0, "{}", failed.stdout);
    assert_eq!(app.state_text(), state);
    fs::remove_dir(app.report()).unwrap();
    let records = answer_records(&state);
    later_ok(&app, LATER_CHANGES[0], "After-1");
    assert_eq!(answer_records(&app.state_text()), records);
}
