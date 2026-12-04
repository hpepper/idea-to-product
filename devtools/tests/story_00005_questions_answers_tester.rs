//! Tester cases for questions and answers through the command line entry point.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`: WFST-AR-00037, WFST-FR-00041,
//! WFST-FR-00120 to WFST-FR-00129, WFST-FR-00131, WFST-FR-00134, WFST-FR-00139, and
//! WFST-FR-00140, for WFST-STORY-00005-Criterion-1 to Criterion-4 in
//! `devtools/docs/USER_STORIES.md`.
//! Each case runs the commands an agent runs and reads the result back from the state file,
//! so a value that the command line or the store changes shows as a difference.
//! Each test name starts with the requirement ID it verifies.
//! All data is synthetic.

mod cli_support;

use std::ffi::OsString;
use std::process::Command;

use cli_support::{App, TODAY, approved_plan, assert_refusal};
use devtools::cli::run;

/// A probe request ID for commands that must be refused.
const PROBE: &str = "Probe-1";

fn owned(args: &[&str]) -> Vec<String> {
    args.iter().map(|arg| (*arg).to_owned()).collect()
}

fn refs(args: &[String]) -> Vec<&str> {
    args.iter().map(String::as_str).collect()
}

fn question_add(id: &str, item: &str, text: &str, options: &[&str], default: &str) -> Vec<String> {
    let mut args = owned(&[
        "question", "add", "--id", id, "--item", item, "--text", text,
    ]);
    for option in options {
        args.extend(owned(&["--option", option]));
    }
    args.extend(owned(&["--default", default]));
    args
}

fn answer_record(
    item: &str,
    question_id: Option<&str>,
    answer: &str,
    approves: bool,
) -> Vec<String> {
    let mut args = owned(&[
        "answer",
        "record",
        "--item",
        item,
        "--agent",
        "orchestrator",
        "--question",
        "Synthetic question?",
        "--answer",
        answer,
    ]);
    if let Some(id) = question_id {
        args.extend(owned(&["--question-id", id]));
    }
    if approves {
        args.push("--approves-plan".to_owned());
    }
    args
}

fn change(app: &App, args: &[String]) -> String {
    app.change(&refs(args))
}

/// Runs a state-changing command with a request ID and the planner as caller,
/// and checks the refusal status and that neither file changed.
fn refused(app: &App, args: &[String], status: u16) -> String {
    let mut all = refs(args);
    all.extend(["--request", PROBE, "--by", "planner"]);
    app.refused(&all, status).stderr
}

fn question_ids(app: &App) -> Vec<String> {
    app.plan()
        .questions()
        .iter()
        .map(|question| question.id.as_str().to_owned())
        .collect()
}

/// Req-1 approved, Story-1 in Inc-1, and Task-1, without the plan approval.
fn unapproved_plan(app: &App) {
    app.change(&["req", "status", "--id", "Req-1", "--status", "draft"]);
    app.change(&["req", "status", "--id", "Req-1", "--status", "approved"]);
    app.change(&["story", "add", "--id", "Story-1", "--increment", "Inc-1"]);
    app.change(&[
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
        "Criterion-1",
        "--covers",
        "Req-1",
    ]);
}

fn utc_today() -> String {
    let output = Command::new("date").args(["-u", "+%F"]).output().unwrap();
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

fn is_iso_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit())
}

// WFST-FR-00120: every field of a pending question, read back from the state file.

#[test]
fn wfst_fr_00120_tester_question_add_stores_every_field_in_the_state_file() {
    let app = App::new("tester_00120_fields");
    approved_plan(&app);
    let text = "Split Task-1? a=b | # * `c` <b>x</b> 'q' \"d\" \\e";
    let options = ["split now", "ja, sp\u{e4}ter", "keep | as is"];
    change(
        &app,
        &question_add("Q-7", "Task-1", text, &options, "ja, sp\u{e4}ter"),
    );
    change(
        &app,
        &question_add("Q-3", "Story-1", "Second?", &["only"], "only"),
    );

    let plan = app.plan();
    let stored = &plan.questions()[0];
    assert_eq!(stored.id.as_str(), "Q-7");
    assert_eq!(stored.item_key.as_str(), "Task-1");
    assert_eq!(stored.text.as_str(), text);
    let stored_options: Vec<&str> = stored
        .options
        .iter()
        .map(|option| option.as_str())
        .collect();
    assert_eq!(stored_options, options);
    assert_eq!(stored.default.as_str(), "ja, sp\u{e4}ter");
    assert_eq!(question_ids(&app), ["Q-7", "Q-3"]);
    app.assert_report_current();
}

// WFST-FR-00121: a question ID is used once, by a pending question or a recorded answer.

#[test]
fn wfst_fr_00121_tester_refuses_question_id_of_a_pending_question_or_an_answer() {
    let app = App::new("tester_00121_ids");
    approved_plan(&app);
    change(
        &app,
        &question_add("Q-1", "Task-1", "First?", &["yes"], "yes"),
    );
    // Same ID, other item, other text: still the same question ID.
    let stderr = refused(
        &app,
        &question_add("Q-1", "Story-1", "Other?", &["no"], "no"),
        409,
    );
    assert!(stderr.contains("Q-1"), "{stderr}");

    change(&app, &answer_record("Task-1", Some("Q-1"), "Yes.", false));
    assert!(question_ids(&app).is_empty());
    // The answered question ID stays used through the recorded answer.
    refused(
        &app,
        &question_add("Q-1", "Task-1", "First?", &["yes"], "yes"),
        409,
    );

    // IDs that only resemble Q-1 are distinct.
    for id in ["Q-10", "Q-1a", "q-1"] {
        change(
            &app,
            &question_add(id, "Task-1", "Near miss?", &["yes"], "yes"),
        );
    }
    assert_eq!(question_ids(&app), ["Q-10", "Q-1a", "q-1"]);
}

// WFST-FR-00122 and WFST-STORY-00005-Criterion-3: the answer removes its question only.

#[test]
fn wfst_fr_00122_tester_answer_removes_the_named_question_from_list_and_next() {
    let app = App::new("tester_00122_remove");
    approved_plan(&app);
    change(
        &app,
        &question_add("Q-1", "Task-1", "First?", &["yes", "no"], "no"),
    );
    change(
        &app,
        &question_add("Q-2", "Task-1", "Second?", &["yes", "no"], "yes"),
    );
    assert!(
        app.ok(&["next"])
            .starts_with("Ask product owner: pending questions\n")
    );

    change(&app, &answer_record("Task-1", Some("Q-1"), "No.", false));
    assert_eq!(question_ids(&app), ["Q-2"]);
    let next = app.ok(&["next"]);
    assert!(
        !next.contains("Question: Q-1\t") && next.contains("Question: Q-2\t"),
        "{next}"
    );

    change(&app, &answer_record("Task-1", Some("Q-2"), "Yes.", false));
    assert_eq!(app.ok(&["question", "list"]), "Questions: none\n");
    let next = app.ok(&["next"]);
    assert!(!next.starts_with("Ask product owner"), "{next}");
    app.assert_report_current();
}

// WFST-FR-00123: an answer may name only a pending question.

#[test]
fn wfst_fr_00123_tester_refuses_answer_naming_a_question_that_is_not_pending() {
    let app = App::new("tester_00123_unknown");
    approved_plan(&app);
    change(
        &app,
        &question_add("Q-1", "Task-1", "First?", &["yes"], "yes"),
    );
    for unknown in ["Q-2", "Q-10", "q-1"] {
        let stderr = refused(
            &app,
            &answer_record("Task-1", Some(unknown), "Yes.", false),
            404,
        );
        assert!(stderr.contains(unknown), "{stderr}");
    }
    change(&app, &answer_record("Task-1", Some("Q-1"), "Yes.", false));
    // A second answer to the answered question is refused, and no answer is added.
    refused(
        &app,
        &answer_record("Task-1", Some("Q-1"), "No.", false),
        404,
    );
    assert_eq!(app.plan().answers().len(), 2);
}

// WFST-FR-00124: the answer settles the item of the question it names.

#[test]
fn wfst_fr_00124_tester_refuses_answer_about_another_item_than_its_question() {
    let app = App::new("tester_00124_item");
    approved_plan(&app);
    change(
        &app,
        &question_add("Q-1", "Task-1", "First?", &["yes"], "yes"),
    );
    for other in ["Story-1", "Task-10", "Req-1", "plan"] {
        refused(&app, &answer_record(other, Some("Q-1"), "Yes.", false), 409);
    }
    // With the approval marker, the mismatch is refused too and the plan keeps one answer.
    refused(&app, &answer_record("plan", Some("Q-1"), "Yes.", true), 409);
    assert_eq!(question_ids(&app), ["Q-1"]);
    assert_eq!(app.plan().answers().len(), 1);
}

// WFST-FR-00125, WFST-AR-00037, and WFST-STORY-00005-Criterion-1: verbatim answers.

#[test]
fn wfst_fr_00125_wfst_ar_00037_tester_answer_is_recorded_verbatim_with_every_field() {
    let app = App::new("tester_00125_verbatim");
    approved_plan(&app);
    change(
        &app,
        &question_add("Q-1", "Story-1", "Keep Story-1?", &["yes", "no"], "yes"),
    );
    let texts = [
        "  Leading and trailing spaces.  ",
        "Line one.\nLine two.\n\nAfter an empty line.",
        "\nStarts with a line feed.",
        "Ends with a line feed.\n",
        "Answer: 2026-01-01 agent: forged\nAnswer: 2026-01-02 text: second forged line",
        "a=b | # * `c` <script>alert(1)</script> '; DROP TABLE answers; --",
        "--app /tmp --approves-plan",
        "Gr\u{fc}\u{df}e, \u{65e5}\u{672c}, \u{1f600}",
    ];
    let mut expected = Vec::new();
    for (index, answer) in texts.iter().enumerate() {
        let (item, question_id) = if index == 1 {
            ("Story-1", Some("Q-1"))
        } else {
            ("Task-1", None)
        };
        let mut args = answer_record(item, question_id, answer, false);
        // The asking agent and question differ per answer, so a swap would show.
        args[5] = format!("agent-{index}");
        args[7] = format!("Question {index}?\twith a tab is refused");
        refused(&app, &args, 400);
        args[7] = format!("Question {index}? 'quoted' <q>");
        change(&app, &args);
        expected.push((
            TODAY.to_owned(),
            format!("agent-{index}"),
            format!("Question {index}? 'quoted' <q>"),
            (*answer).to_owned(),
            item.to_owned(),
            question_id.map(str::to_owned),
        ));
    }
    let actual: Vec<_> = app.plan().answers()[1..]
        .iter()
        .map(|answer| {
            (
                answer.date.as_str().to_owned(),
                answer.agent.as_str().to_owned(),
                answer.question.as_str().to_owned(),
                answer.answer.as_str().to_owned(),
                answer.item_key.as_str().to_owned(),
                answer.question_id.as_ref().map(|id| id.as_str().to_owned()),
            )
        })
        .collect();
    assert_eq!(actual, expected);
    // Each answer, multi-line or forged-looking, stays one line of `answer find`.
    let found = app.ok(&["answer", "find", "--item", "Task-1"]);
    assert_eq!(found.lines().count(), texts.len() - 1, "{found}");
    assert!(
        found.lines().all(|line| line.starts_with("Answer: ")),
        "{found}"
    );
}

// WFST-FR-00041 and WFST-STORY-00005-Criterion-2: every answer for the key, and only those.

#[test]
fn wfst_fr_00041_tester_answer_find_returns_every_answer_for_the_exact_key() {
    let app = App::new("tester_00041_find");
    approved_plan(&app);
    change(
        &app,
        &question_add("Q-1", "Task-1", "First?", &["a", "b"], "a"),
    );
    change(&app, &answer_record("Task-1", None, "One.", false));
    change(&app, &answer_record("Task-10", None, "Other task.", false));
    change(&app, &answer_record("Task-1", Some("Q-1"), "Two.", false));
    change(&app, &answer_record("Story-1", None, "Story.", false));
    change(&app, &answer_record("Task-1", None, "Three.", false));

    let found = app.ok(&["answer", "find", "--item", "Task-1"]);
    let answers: Vec<&str> = found
        .lines()
        .map(|line| line.rsplit_once("\ttext: ").unwrap().1)
        .collect();
    assert_eq!(answers, ["One.", "Two.", "Three."], "{found}");
    assert!(
        found
            .lines()
            .nth(1)
            .unwrap()
            .contains("\tquestion-id: Q-1\t"),
        "{found}"
    );

    let plan_answers = app.ok(&["answer", "find", "--item", "plan"]);
    assert_eq!(plan_answers.lines().count(), 1, "{plan_answers}");
    assert!(
        plan_answers.contains("\tapproves-plan: yes\t"),
        "{plan_answers}"
    );

    for none in ["Task-2", "task-1", "Story-99", "Req-1"] {
        assert_eq!(
            app.ok(&["answer", "find", "--item", none]),
            "Answers: none\n",
            "{none}"
        );
    }
    // Hostile keys are refused before any lookup.
    for hostile in [
        "../../etc/passwd",
        "Task-1; rm -rf ~",
        "$(id)",
        "<b>x</b>",
        "' OR '1'='1",
    ] {
        let outcome = app.run(&["answer", "find", "--item", hostile]);
        assert_refusal(&outcome, 400, hostile);
    }
}

// WFST-FR-00126: the approval marker on an answer about `plan` records the approval.

#[test]
fn wfst_fr_00126_tester_answer_with_marker_about_plan_records_the_approval() {
    let app = App::new("tester_00126_approve");
    unapproved_plan(&app);
    assert!(
        app.ok(&["next"])
            .starts_with("Ask product owner: plan approval")
    );
    refused(
        &app,
        &owned(&["task", "state", "--id", "Task-1", "--to", "in-progress"]),
        409,
    );

    // An answer about the plan without the marker approves nothing.
    change(&app, &answer_record("plan", None, "Yes, approved.", false));
    assert!(!app.plan().is_approved());
    assert!(
        app.ok(&["next"])
            .starts_with("Ask product owner: plan approval")
    );

    // The approval through a pending plan question also removes the question.
    change(
        &app,
        &question_add(
            "Q-1",
            "plan",
            "Approve the plan?",
            &["approve", "reject"],
            "approve",
        ),
    );
    change(&app, &answer_record("plan", Some("Q-1"), "approve", true));
    assert!(app.plan().is_approved());
    assert!(question_ids(&app).is_empty());
    assert_eq!(app.ok(&["next"]), "Hand off to developer: Task-1\n");
    app.change(&["task", "state", "--id", "Task-1", "--to", "in-progress"]);
}

// WFST-FR-00127: the marker is refused on every item key other than `plan`.

#[test]
fn wfst_fr_00127_tester_refuses_the_marker_on_every_other_item_key() {
    let app = App::new("tester_00127_marker");
    unapproved_plan(&app);
    change(
        &app,
        &question_add("Q-1", "Task-1", "Approve?", &["yes"], "yes"),
    );
    for key in [
        "Task-1",
        "Story-1",
        "Req-1",
        "Story-99",
        "Plan",
        "PLAN",
        "plan-1",
        "Task-plan",
    ] {
        let stderr = refused(&app, &answer_record(key, None, "Yes.", true), 400);
        assert!(stderr.contains(key), "{stderr}");
    }
    refused(
        &app,
        &answer_record("Task-1", Some("Q-1"), "Yes.", true),
        400,
    );
    assert!(!app.plan().is_approved());
    assert_eq!(question_ids(&app), ["Q-1"]);
    assert!(app.plan().answers().is_empty());
}

// WFST-FR-00128: `plan` is reserved as an item key.

#[test]
fn wfst_fr_00128_tester_refuses_plan_as_story_task_or_requirement_id() {
    let app = App::new("tester_00128_reserved");
    approved_plan(&app);
    let commands = [
        owned(&["story", "add", "--id", "plan", "--increment", "Inc-1"]),
        owned(&[
            "task",
            "add",
            "--id",
            "plan",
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
        ]),
        owned(&["req", "status", "--id", "plan", "--status", "draft"]),
    ];
    for command in &commands {
        let stderr = refused(&app, command, 400);
        assert!(stderr.contains("plan"), "{stderr}");
    }
}

// WFST-FR-00129: the approval stays through every kind of later command.

#[test]
fn wfst_fr_00129_tester_approval_survives_every_kind_of_later_command() {
    let app = App::new("tester_00129_every_kind");
    approved_plan(&app);
    let check = |step: &str| {
        assert!(app.plan().is_approved(), "approval lost after {step}");
        let next = app.ok(&["next"]);
        assert!(
            !next.starts_with("Ask product owner: plan approval"),
            "{step}: {next}"
        );
    };
    let steps: Vec<&[&str]> = vec![
        &["req", "status", "--id", "Req-2", "--status", "draft"],
        &["req", "status", "--id", "Req-2", "--status", "approved"],
        &["req", "status", "--id", "Req-3", "--status", "draft"],
        &["req", "status", "--id", "Req-3", "--status", "retired"],
        &["story", "add", "--id", "Story-2", "--increment", "Inc-2"],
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
            "--done-when",
            "Criterion-1",
            "--covers",
            "Req-2",
        ],
        &[
            "task",
            "update",
            "--id",
            "Task-2",
            "--done-when",
            "Criterion-2",
        ],
        &[
            "finding",
            "record",
            "--agent",
            "tester",
            "--item",
            "Task-1",
            "--location",
            "src/a.rs, fn a",
            "--text",
            "Synthetic finding",
        ],
        &["finding", "close", "--id", "Finding-1", "--reason", "Fixed"],
        &["finding", "reopen", "--id", "Finding-1", "--reason", "Back"],
        &[
            "question",
            "add",
            "--id",
            "Q-1",
            "--item",
            "plan",
            "--text",
            "Re-plan?",
            "--option",
            "keep",
            "--option",
            "drop",
            "--default",
            "keep",
        ],
        &[
            "answer",
            "record",
            "--item",
            "plan",
            "--agent",
            "orchestrator",
            "--question",
            "Re-plan?",
            "--answer",
            "drop the approval",
            "--question-id",
            "Q-1",
        ],
        &["task", "state", "--id", "Task-1", "--to", "in-progress"],
        &["task", "state", "--id", "Task-1", "--to", "verified"],
        &["task", "state", "--id", "Task-1", "--to", "done"],
        &[
            "acceptance",
            "record",
            "--story",
            "Story-1",
            "--result",
            "failed",
            "--test-file",
            "tests/a.rs",
        ],
        &[
            "acceptance",
            "record",
            "--story",
            "Story-1",
            "--result",
            "passed",
            "--test-file",
            "tests/a.rs",
        ],
        &["story", "reopen", "--id", "Story-1", "--recheck", "Req-1"],
        &["story", "defer", "--id", "Story-2"],
        &[
            "story",
            "bring-back",
            "--id",
            "Story-2",
            "--increment",
            "Inc-2",
        ],
        &["story", "retire", "--id", "Story-2"],
    ];
    for step in steps {
        app.change(step);
        check(&step.join(" "));
    }
    // Refused commands, among them a second marker on another key and an import.
    refused(&app, &answer_record("Task-1", None, "Yes.", true), 400);
    check("refused marker");
    refused(&app, &owned(&["import", "--file", "missing.txt"]), 409);
    check("refused import");
    for read in [
        &["question", "list"][..],
        &["report"],
        &["revision"],
        &["finding", "list"],
    ] {
        app.ok(read);
        check(&read.join(" "));
    }
    app.assert_report_current();
}

// WFST-FR-00131: the answer date is the current UTC date in `YYYY-MM-DD`.

#[test]
fn wfst_fr_00131_tester_answer_date_is_the_given_day_in_process() {
    let app = App::new("tester_00131_in_process");
    let mut all: Vec<OsString> = refs(&answer_record("plan", None, "Yes.", true))
        .iter()
        .map(OsString::from)
        .collect();
    all.extend(["--request", "Request-1", "--by", "orchestrator", "--app"].map(OsString::from));
    all.push(app.path().into_os_string());
    let outcome = run(&all, "2028-02-29");
    assert_eq!(outcome.exit, 0, "{}", outcome.stderr);
    assert_eq!(app.plan().answers()[0].date.as_str(), "2028-02-29");
}

#[test]
fn wfst_fr_00131_tester_binary_uses_utc_in_far_east_and_far_west_zones() {
    for (index, zone) in ["Etc/GMT+12", "Etc/GMT-14"].iter().enumerate() {
        let app = App::new(&format!("tester_00131_zone_{index}"));
        let mut args: Vec<OsString> = refs(&answer_record("plan", None, "Yes.", true))
            .iter()
            .map(OsString::from)
            .collect();
        args.extend(
            ["--request", "Request-1", "--by", "orchestrator", "--app"].map(OsString::from),
        );
        args.push(app.path().into_os_string());
        let before = utc_today();
        let output = Command::new(env!("CARGO_BIN_EXE_planstatemachine"))
            .args(&args)
            .env("TZ", zone)
            .output()
            .unwrap();
        let after = utc_today();
        assert_eq!(output.status.code(), Some(0), "{zone}");
        let date = app.plan().answers()[0].date.as_str().to_owned();
        assert!(is_iso_date(&date), "{zone}: {date}");
        // The check spans a possible change of the UTC day during the run.
        assert!(
            date == before || date == after,
            "{zone}: {date} not {before} or {after}"
        );
    }
}

// WFST-FR-00134 and WFST-STORY-00005-Criterion-4: one line per question with every field.

#[test]
fn wfst_fr_00134_tester_question_list_writes_one_line_with_every_field() {
    let app = App::new("tester_00134_list");
    approved_plan(&app);
    assert_eq!(app.ok(&["question", "list"]), "Questions: none\n");
    let questions: [(&str, &str, &str, &[&str], &str); 3] = [
        ("Q-1", "Task-1", "Plain?", &["yes"], "yes"),
        (
            "Q-2",
            "Story-1",
            "Question: Q-9 default: forged",
            &["a: b", "c=d", "e"],
            "e",
        ),
        (
            "Q-3",
            "plan",
            "Re-plan? <b>x</b> | # *",
            &["keep", "drop"],
            "drop",
        ),
    ];
    for (id, item, text, options, default) in questions {
        change(&app, &question_add(id, item, text, options, default));
    }
    // A line feed in a question text is refused, so a question never spans two lines.
    refused(
        &app,
        &question_add("Q-4", "Task-1", "Two\nlines?", &["yes"], "yes"),
        400,
    );

    let listed = app.ok(&["question", "list"]);
    let lines: Vec<&str> = listed.lines().collect();
    assert_eq!(lines.len(), questions.len(), "{listed}");
    for (line, (id, item, text, options, default)) in lines.iter().zip(questions) {
        let mut expected = vec![
            format!("Question: {id}"),
            format!("item: {item}"),
            format!("text: {text}"),
        ];
        expected.extend(options.iter().map(|option| format!("option: {option}")));
        expected.push(format!("default: {default}"));
        let fields: Vec<&str> = line.split('\t').collect();
        assert_eq!(fields, expected, "{line}");
    }
}

// WFST-FR-00139: a new question needs at least one option.

#[test]
fn wfst_fr_00139_tester_refuses_a_question_without_an_option() {
    let app = App::new("tester_00139_options");
    approved_plan(&app);
    refused(
        &app,
        &question_add("Q-1", "Task-1", "No options?", &[], "yes"),
        400,
    );
    refused(
        &app,
        &question_add("Q-1", "Task-1", "Empty option?", &[""], ""),
        400,
    );
    refused(
        &app,
        &question_add("Q-1", "Task-1", "Blank option?", &["  "], "  "),
        400,
    );
    assert!(question_ids(&app).is_empty());
    // The boundary: one option is enough.
    change(
        &app,
        &question_add("Q-1", "Task-1", "One option?", &["only"], "only"),
    );
    assert_eq!(question_ids(&app), ["Q-1"]);
}

// WFST-FR-00140: the default must equal one of the options.

#[test]
fn wfst_fr_00140_tester_refuses_a_default_that_is_not_an_option() {
    let app = App::new("tester_00140_default");
    approved_plan(&app);
    let options = ["keep", "split", "drop"];
    // A Cyrillic letter, a case change, padding, a join, and a prefix are near misses.
    for default in [
        "k\u{435}ep",
        "Keep",
        " keep",
        "keep ",
        "keep, split",
        "kee",
        "none",
    ] {
        let stderr = refused(
            &app,
            &question_add("Q-1", "Task-1", "Which?", &options, default),
            400,
        );
        assert!(stderr.contains("Q-1"), "{stderr}");
    }
    assert!(question_ids(&app).is_empty());
    change(
        &app,
        &question_add("Q-1", "Task-1", "Which?", &options, "drop"),
    );
    assert_eq!(app.plan().questions()[0].default.as_str(), "drop");
}

// Security: wrong callers and hostile item keys never reach the questions or answers.

#[test]
fn wfst_fr_00125_tester_wrong_callers_and_hostile_keys_change_nothing() {
    let app = App::new("tester_security");
    approved_plan(&app);
    let commands = [
        question_add("Q-1", "Task-1", "Which?", &["yes"], "yes"),
        answer_record("Task-1", None, "Yes.", false),
        answer_record("plan", None, "Yes.", true),
    ];
    for command in &commands {
        for caller in [
            "developer",
            "tester",
            "reviewer",
            "product-owner",
            "Planner",
        ] {
            let mut all = refs(command);
            all.extend(["--request", PROBE, "--by", caller]);
            app.refused(&all, 403);
        }
    }
    for hostile in [
        "../../etc/passwd",
        "Task-1; rm -rf ~",
        "$(id)",
        "<script>x</script>",
        "' OR '1'='1",
    ] {
        refused(
            &app,
            &question_add("Q-1", hostile, "Which?", &["yes"], "yes"),
            400,
        );
        refused(
            &app,
            &question_add(hostile, "Task-1", "Which?", &["yes"], "yes"),
            400,
        );
        refused(&app, &answer_record(hostile, None, "Yes.", false), 400);
        refused(
            &app,
            &answer_record("Task-1", Some(hostile), "Yes.", false),
            400,
        );
    }
    assert!(question_ids(&app).is_empty());
    assert_eq!(app.plan().answers().len(), 1);
}
