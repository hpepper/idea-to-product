//! Derived story, increment, and requirement state, tested by the tester for Task-7.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`: WFST-AR-00055, WFST-AR-00093,
//! WFST-FR-00020, WFST-FR-00025 to WFST-FR-00029, WFST-FR-00031 to WFST-FR-00034,
//! WFST-FR-00045 to WFST-FR-00047, WFST-FR-00050 to WFST-FR-00052,
//! WFST-FR-00054 to WFST-FR-00057, WFST-FR-00073, WFST-FR-00074,
//! WFST-FR-00079 to WFST-FR-00096, and WFST-FR-00204,
//! for WFST-STORY-00003-Criterion-1 to Criterion-5 and Criterion-7
//! in `devtools/docs/USER_STORIES.md`.
//! Every case runs through the command line entry point and reads the result back
//! from `story show`, the status report, or the state file, never from the library model.
//! Each test name starts with the criterion or requirement ID it verifies.
//! All data is synthetic.

mod cli_support;

use std::fs;

use cli_support::{App, CHANGE_COMMANDS, approved_plan};
use devtools::cli::Outcome;

/// The seven story states of WFST-FR-00026, as the tool names them.
const STORY_STATES: [&str; 7] = [
    "planned",
    "in-progress",
    "waiting",
    "ready-for-acceptance",
    "done",
    "deferred",
    "retired",
];

/// Runs a command that must be refused with a client status (4xx),
/// and checks that the refusal changed neither the state file nor the report.
fn refused(app: &App, args: &[&str]) -> Outcome {
    let state = fs::read(app.state()).ok();
    let report = fs::read(app.report()).ok();
    let outcome = app.run(args);
    assert_eq!(outcome.exit, 4, "{args:?} not refused: {}", outcome.stdout);
    assert!(
        outcome.stderr.starts_with('4'),
        "{args:?}: {}",
        outcome.stderr
    );
    assert!(outcome.stdout.is_empty(), "{args:?}: {}", outcome.stdout);
    assert_eq!(
        fs::read(app.state()).ok(),
        state,
        "state changed by {args:?}"
    );
    assert_eq!(
        fs::read(app.report()).ok(),
        report,
        "report changed by {args:?}"
    );
    outcome
}

/// Runs a state-changing command that must be refused, with a fresh request ID.
fn change_refused(app: &App, args: &[&str]) -> Outcome {
    let mut all = args.to_vec();
    all.extend(["--request", "Probe-refused"]);
    refused(app, &all)
}

fn field(output: &str, key: &str) -> Vec<String> {
    let prefix = format!("{key}: ");
    output
        .lines()
        .filter_map(|line| line.strip_prefix(&prefix))
        .map(ToOwned::to_owned)
        .collect()
}

fn story_state(app: &App, story: &str) -> String {
    let shown = app.ok(&["story", "show", "--id", story]);
    field(&shown, "State").remove(0)
}

fn story_field(app: &App, story: &str, key: &str) -> Vec<String> {
    field(&app.ok(&["story", "show", "--id", story]), key)
}

fn task_state(app: &App, task: &str) -> String {
    field(&app.ok(&["task", "show", "--id", task]), "State").remove(0)
}

fn report(app: &App) -> String {
    fs::read_to_string(app.report()).unwrap()
}

/// The report line that starts with `- <item>: `.
fn report_line(app: &App, item: &str) -> String {
    let prefix = format!("- {item}: ");
    report(app)
        .lines()
        .find(|line| line.starts_with(&prefix))
        .unwrap_or_else(|| panic!("no report line for {item}"))
        .to_owned()
}

fn add_story(app: &App, story: &str, increment: &str) {
    app.change(&["story", "add", "--id", story, "--increment", increment]);
}

fn add_task(app: &App, task: &str, story: &str, covers: &[&str]) {
    let mut args = vec![
        "task",
        "add",
        "--id",
        task,
        "--story",
        story,
        "--kind",
        "story",
        "--increment",
        "Inc-1",
        "--done-when",
        "Criterion-1",
    ];
    for req in covers {
        args.extend(["--covers", req]);
    }
    app.change(&args);
}

fn to(app: &App, task: &str, state: &str) -> String {
    if state == "waiting" {
        app.change(&[
            "task",
            "state",
            "--id",
            task,
            "--to",
            state,
            "--reason",
            "Waits for a synthetic vendor",
        ])
    } else {
        app.change(&["task", "state", "--id", task, "--to", state])
    }
}

/// Moves a task from planned to done and returns the output of the last change.
fn finish(app: &App, task: &str) -> String {
    to(app, task, "in-progress");
    to(app, task, "verified");
    to(app, task, "done")
}

fn accept(app: &App, story: &str, result: &str) -> String {
    app.change(&["acceptance", "record", "--story", story, "--result", result])
}

fn req(app: &App, id: &str, status: &str) {
    app.change(&["req", "status", "--id", id, "--status", status]);
}

fn named(test: &str) -> App {
    let app = App::new(test);
    approved_plan(&app);
    app
}

#[test]
fn wfst_story_00003_criterion_1_last_finished_task_makes_story_ready_without_further_command() {
    let app = named("c1_last_task_done");
    add_task(&app, "Task-2", "Story-1", &[]);
    let first = finish(&app, "Task-1");
    assert_eq!(story_state(&app, "Story-1"), "in-progress");
    assert!(!first.contains("Story acceptance"), "{first}");
    let last = finish(&app, "Task-2");
    assert!(last.contains("Story acceptance: Story-1\n"), "{last}");
    assert_eq!(story_state(&app, "Story-1"), "ready-for-acceptance");
    assert!(
        report_line(&app, "Story-1").starts_with("- Story-1: ready-for-acceptance,"),
        "{}",
        report(&app)
    );
    app.assert_report_current();
}

#[test]
fn wfst_story_00003_criterion_1_wfst_fr_00026_retiring_the_last_open_task_makes_story_ready() {
    let app = named("c1_last_task_retired");
    add_task(&app, "Task-2", "Story-1", &[]);
    finish(&app, "Task-1");
    let output = to(&app, "Task-2", "retired");
    assert!(output.contains("Story acceptance: Story-1\n"), "{output}");
    assert_eq!(story_state(&app, "Story-1"), "ready-for-acceptance");
}

#[test]
fn wfst_story_00003_criterion_2_wfst_fr_00026_every_story_state_is_reachable_and_shown() {
    let app = named("c2_seven_states");
    let cases = [
        ("Story-2", "planned"),
        ("Story-3", "in-progress"),
        ("Story-4", "waiting"),
        ("Story-5", "ready-for-acceptance"),
        ("Story-6", "done"),
        ("Story-7", "deferred"),
        ("Story-8", "retired"),
    ];
    for (n, (story, _)) in cases.iter().enumerate() {
        add_story(&app, story, "Inc-1");
        add_task(&app, &format!("Task-{}", n + 2), story, &[]);
    }
    to(&app, "Task-3", "in-progress");
    to(&app, "Task-4", "waiting");
    finish(&app, "Task-5");
    finish(&app, "Task-6");
    accept(&app, "Story-6", "passed");
    finish(&app, "Task-7");
    accept(&app, "Story-7", "passed");
    app.change(&["story", "defer", "--id", "Story-7"]);
    finish(&app, "Task-8");
    accept(&app, "Story-8", "passed");
    app.change(&["story", "retire", "--id", "Story-8"]);
    for (story, state) in cases {
        assert_eq!(story_state(&app, story), state, "{story}");
        assert!(
            report_line(&app, story).starts_with(&format!("- {story}: {state},")),
            "{story}"
        );
        assert!(STORY_STATES.contains(&state));
    }
    app.assert_report_current();
}

#[test]
fn wfst_fr_00026_first_match_order_over_task_mixes() {
    let app = named("fr26_mixes");
    add_task(&app, "Task-2", "Story-1", &[]);
    // Planned and waiting: waiting needs every task that is not done to wait.
    to(&app, "Task-2", "waiting");
    assert_eq!(story_state(&app, "Story-1"), "in-progress");
    // Done and waiting: waiting.
    finish(&app, "Task-1");
    assert_eq!(story_state(&app, "Story-1"), "waiting");
    // Done and in progress: in progress.
    to(&app, "Task-2", "planned");
    to(&app, "Task-2", "in-progress");
    assert_eq!(story_state(&app, "Story-1"), "in-progress");
    // Done and verified: in progress, not ready.
    to(&app, "Task-2", "verified");
    assert_eq!(story_state(&app, "Story-1"), "in-progress");
    // Planned and retired: retired tasks are ignored, so planned.
    add_story(&app, "Story-2", "Inc-1");
    add_task(&app, "Task-3", "Story-2", &[]);
    add_task(&app, "Task-4", "Story-2", &[]);
    to(&app, "Task-4", "retired");
    assert_eq!(story_state(&app, "Story-2"), "planned");
}

#[test]
fn wfst_fr_00026_deferred_and_retired_win_over_task_states() {
    let app = named("fr26_precedence");
    finish(&app, "Task-1");
    accept(&app, "Story-1", "passed");
    assert_eq!(story_state(&app, "Story-1"), "done");
    app.change(&["story", "defer", "--id", "Story-1"]);
    assert_eq!(story_state(&app, "Story-1"), "deferred");
    app.change(&["story", "retire", "--id", "Story-1"]);
    assert_eq!(story_state(&app, "Story-1"), "retired");
    assert_eq!(task_state(&app, "Task-1"), "done");
}

#[test]
fn wfst_fr_00027_story_without_tasks_is_ready_then_done() {
    let app = named("fr27_no_tasks");
    add_story(&app, "Story-2", "Inc-1");
    assert_eq!(story_state(&app, "Story-2"), "ready-for-acceptance");
    accept(&app, "Story-2", "passed");
    assert_eq!(story_state(&app, "Story-2"), "done");
}

#[test]
fn wfst_story_00003_criterion_3_wfst_fr_00032_increment_done_only_when_every_story_done_or_retired()
{
    let app = named("c3_increment");
    add_story(&app, "Story-2", "Inc-1");
    add_task(&app, "Task-2", "Story-2", &[]);
    add_story(&app, "Story-3", "Inc-2");
    add_task(&app, "Task-3", "Story-3", &[]);
    finish(&app, "Task-1");
    let passed = accept(&app, "Story-1", "passed");
    assert!(passed.contains("Story done: Story-1\n"), "{passed}");
    assert!(!passed.contains("Increment done"), "{passed}");
    assert_eq!(report_line(&app, "Inc-1"), "- Inc-1: not done");
    // A waiting story keeps the increment open.
    to(&app, "Task-2", "waiting");
    assert_eq!(report_line(&app, "Inc-1"), "- Inc-1: not done");
    // A ready story keeps the increment open.
    to(&app, "Task-2", "planned");
    to(&app, "Task-2", "in-progress");
    to(&app, "Task-2", "verified");
    let ready = to(&app, "Task-2", "done");
    assert!(!ready.contains("Increment done"), "{ready}");
    assert_eq!(report_line(&app, "Inc-1"), "- Inc-1: not done");
    // A retired story counts as finished; another increment does not.
    let retired = app.change(&["story", "retire", "--id", "Story-2"]);
    assert!(retired.contains("Increment done: Inc-1\n"), "{retired}");
    assert!(!retired.contains("Increment done: Inc-2"), "{retired}");
    assert_eq!(report_line(&app, "Inc-1"), "- Inc-1: done");
    assert_eq!(report_line(&app, "Inc-2"), "- Inc-2: not done");
}

#[test]
fn wfst_story_00003_criterion_3_deferred_story_leaves_its_increment() {
    let app = named("c3_deferred");
    add_story(&app, "Story-2", "Inc-1");
    add_task(&app, "Task-2", "Story-2", &[]);
    to(&app, "Task-2", "in-progress");
    finish(&app, "Task-1");
    accept(&app, "Story-1", "passed");
    assert_eq!(report_line(&app, "Inc-1"), "- Inc-1: not done");
    let deferred = app.change(&["story", "defer", "--id", "Story-2"]);
    assert!(deferred.contains("Increment done: Inc-1\n"), "{deferred}");
    assert_eq!(report_line(&app, "Inc-1"), "- Inc-1: done");
    // Bringing the story back into the increment reopens the increment.
    app.change(&[
        "story",
        "bring-back",
        "--id",
        "Story-2",
        "--increment",
        "Inc-1",
    ]);
    assert_eq!(report_line(&app, "Inc-1"), "- Inc-1: not done");
}

#[test]
fn wfst_story_00003_criterion_4_derived_state_cannot_be_set_by_any_command() {
    let app = named("c4_no_direct_set");
    add_task(&app, "Task-2", "Story-1", &[]);
    to(&app, "Task-1", "in-progress");
    let probes: [&[&str]; 14] = [
        &[
            "story",
            "add",
            "--id",
            "Story-2",
            "--increment",
            "Inc-1",
            "--state",
            "done",
        ],
        &[
            "story",
            "add",
            "--id",
            "Story-2",
            "--increment",
            "Inc-1",
            "--acceptance",
            "passed",
        ],
        &["story", "reopen", "--id", "Story-1", "--state", "done"],
        &[
            "story",
            "bring-back",
            "--id",
            "Story-1",
            "--increment",
            "Inc-1",
            "--to",
            "done",
        ],
        &[
            "story",
            "set",
            "--id",
            "Story-1",
            "--to",
            "ready-for-acceptance",
        ],
        &["story", "accept", "--id", "Story-1"],
        &["increment", "add", "--id", "Inc-1", "--done"],
        &["task", "state", "--id", "Inc-1", "--to", "done"],
        &["task", "update", "--id", "Task-1", "--state", "done"],
        &["task", "update", "--id", "Task-1", "--story-state", "done"],
        &[
            "task",
            "add",
            "--id",
            "Task-3",
            "--story",
            "Story-1",
            "--kind",
            "story",
            "--increment",
            "Inc-1",
            "--state",
            "done",
        ],
        &[
            "acceptance",
            "record",
            "--story",
            "Story-1",
            "--result",
            "passed",
        ],
        &[
            "acceptance",
            "record",
            "--story",
            "Inc-1",
            "--result",
            "passed",
        ],
        &[
            "acceptance",
            "record",
            "--story",
            "Story-1",
            "--result",
            "ready-for-acceptance",
        ],
    ];
    for probe in probes {
        change_refused(&app, probe);
    }
    assert_eq!(story_state(&app, "Story-1"), "in-progress");
    assert_eq!(story_field(&app, "Story-1", "Acceptance"), ["pending"]);
    assert_eq!(report_line(&app, "Inc-1"), "- Inc-1: not done");
    assert!(!app.state_text().contains("Story-2"));
}

#[test]
fn wfst_story_00003_criterion_4_import_cannot_carry_a_derived_state() {
    const STORY: &str = "story\tid=Story-1\tincrement=Inc-1\tacceptance=pending\tfailed=0";
    for (name, records) in [
        (
            "story_state",
            format!("increment\tid=Inc-1\n{STORY}\tplacement=active\tstate=done"),
        ),
        (
            "story_placement_done",
            format!("increment\tid=Inc-1\n{STORY}\tplacement=done"),
        ),
        (
            "increment_done",
            format!("increment\tid=Inc-1\tdone=yes\n{STORY}\tplacement=active"),
        ),
    ] {
        let app = App::new(&format!("c4_import_{name}"));
        let text = format!("planstatemachine-state 1\n{records}\n");
        let file = app.root.join("import.txt");
        fs::write(&file, text).unwrap();
        let outcome = app.run(&[
            "import",
            "--file",
            &file.display().to_string(),
            "--request",
            "Import-1",
        ]);
        assert_eq!(outcome.exit, 4, "{name}: {}", outcome.stdout);
        assert!(
            outcome.stderr.starts_with("422 "),
            "{name}: {}",
            outcome.stderr
        );
        assert!(
            !app.state().exists() || !app.state_text().contains("Story-1"),
            "{name}"
        );
    }
    // Control: the same file without the derived field is accepted.
    let app = App::new("c4_import_control");
    let file = app.root.join("import.txt");
    fs::write(
        &file,
        format!("planstatemachine-state 1\nincrement\tid=Inc-1\n{STORY}\tplacement=active\n"),
    )
    .unwrap();
    let outcome = app.run(&[
        "import",
        "--file",
        &file.display().to_string(),
        "--request",
        "Import-1",
    ]);
    assert_eq!(outcome.exit, 0, "{}", outcome.stderr);
    assert_eq!(story_state(&app, "Story-1"), "ready-for-acceptance");
}

#[test]
fn wfst_story_00003_criterion_7_wfst_fr_00094_passed_acceptance_moves_ready_story_to_done() {
    let app = named("c7_passed");
    finish(&app, "Task-1");
    assert_eq!(story_state(&app, "Story-1"), "ready-for-acceptance");
    let output = accept(&app, "Story-1", "passed");
    assert!(
        output.starts_with("Story done: Story-1\nIncrement done: Inc-1\n"),
        "{output}"
    );
    assert_eq!(story_state(&app, "Story-1"), "done");
    assert_eq!(story_field(&app, "Story-1", "Acceptance"), ["passed"]);
    app.assert_report_current();
}

#[test]
fn wfst_fr_00093_wfst_fr_00029_failed_acceptance_keeps_story_ready_and_counts() {
    let app = named("fr93_failed");
    finish(&app, "Task-1");
    for round in 1..=2 {
        let output = accept(&app, "Story-1", "failed");
        assert!(!output.contains("Story done"), "{output}");
        assert_eq!(story_state(&app, "Story-1"), "ready-for-acceptance");
        assert_eq!(story_field(&app, "Story-1", "Acceptance"), ["pending"]);
        assert_eq!(
            story_field(&app, "Story-1", "Failed acceptance passes"),
            [round.to_string()]
        );
    }
}

#[test]
fn wfst_fr_00028_wfst_fr_00082_wfst_fr_00083_reopen_recheck_and_pass_reset() {
    let app = named("fr28_reset");
    req(&app, "Req-2", "draft");
    req(&app, "Req-2", "approved");
    finish(&app, "Task-1");
    accept(&app, "Story-1", "failed");
    accept(&app, "Story-1", "passed");
    assert_eq!(
        story_field(&app, "Story-1", "Failed acceptance passes"),
        ["0"]
    );
    // The planner sets the acceptance back to pending with re-check IDs.
    app.change(&["story", "reopen", "--id", "Story-1", "--recheck", "Req-1"]);
    assert_eq!(story_state(&app, "Story-1"), "ready-for-acceptance");
    assert_eq!(story_field(&app, "Story-1", "Acceptance"), ["pending"]);
    assert_eq!(story_field(&app, "Story-1", "Re-check"), ["Req-1"]);
    // A second reopen replaces, not adds.
    app.change(&["story", "reopen", "--id", "Story-1", "--recheck", "Req-2"]);
    assert_eq!(story_field(&app, "Story-1", "Re-check"), ["Req-2"]);
    let next = app.ok(&["next"]);
    assert_eq!(next, "Story acceptance: Story-1\nRe-check: Req-2\n");
    accept(&app, "Story-1", "failed");
    assert_eq!(
        story_field(&app, "Story-1", "Failed acceptance passes"),
        ["1"]
    );
    accept(&app, "Story-1", "passed");
    assert_eq!(
        story_field(&app, "Story-1", "Failed acceptance passes"),
        ["0"]
    );
    assert!(story_field(&app, "Story-1", "Re-check").is_empty());
    // A reopen without re-check IDs leaves none.
    app.change(&["story", "reopen", "--id", "Story-1"]);
    assert!(story_field(&app, "Story-1", "Re-check").is_empty());
}

#[test]
fn wfst_fr_00025_story_record_stores_every_field() {
    let app = named("fr25_fields");
    add_story(&app, "Story-2", "Inc-1");
    app.change(&[
        "story",
        "add",
        "--id",
        "Story-3",
        "--increment",
        "Inc-1",
        "--depends",
        "Story-2",
    ]);
    finish(&app, "Task-1");
    app.change(&[
        "acceptance",
        "record",
        "--story",
        "Story-1",
        "--result",
        "failed",
        "--test-file",
        "tests/a.rs",
    ]);
    app.change(&["story", "reopen", "--id", "Story-1", "--recheck", "Req-1"]);
    let text = app.state_text();
    let record = text
        .lines()
        .find(|line| line.starts_with("story\tid=Story-1\t"))
        .unwrap();
    for key in [
        "id=Story-1",
        "increment=Inc-1",
        "depends=",
        "acceptance=pending",
        "failed=1",
        "recheck=Req-1",
        "waivers=",
        "test-files=tests/a.rs",
    ] {
        assert!(record.contains(key), "{key} missing in {record}");
    }
    let dependent = text
        .lines()
        .find(|line| line.starts_with("story\tid=Story-3\t"))
        .unwrap();
    assert!(dependent.contains("depends=Story-2"), "{dependent}");
    assert!(
        !record.contains("state="),
        "story state must be derived: {record}"
    );
}

#[test]
fn wfst_fr_00092_acceptance_adds_each_new_test_file_once() {
    let app = named("fr92_files");
    finish(&app, "Task-1");
    app.change(&[
        "acceptance",
        "record",
        "--story",
        "Story-1",
        "--result",
        "failed",
        "--test-file",
        "tests/a.rs",
        "--test-file",
        "tests/b.rs",
    ]);
    app.change(&[
        "acceptance",
        "record",
        "--story",
        "Story-1",
        "--result",
        "passed",
        "--test-file",
        "tests/b.rs",
        "--test-file",
        "tests/c.rs",
    ]);
    assert_eq!(
        story_field(&app, "Story-1", "Acceptance test file"),
        ["tests/a.rs", "tests/b.rs", "tests/c.rs"]
    );
}

#[test]
fn wfst_fr_00084_acceptance_result_refused_unless_ready() {
    let app = named("fr84_not_ready");
    add_story(&app, "Story-2", "Inc-1");
    add_task(&app, "Task-2", "Story-2", &[]);
    add_story(&app, "Story-3", "Inc-1");
    add_task(&app, "Task-3", "Story-3", &[]);
    add_story(&app, "Story-4", "Inc-1");
    add_task(&app, "Task-4", "Story-4", &[]);
    to(&app, "Task-1", "in-progress");
    to(&app, "Task-2", "waiting");
    app.change(&["story", "defer", "--id", "Story-3"]);
    app.change(&["story", "retire", "--id", "Story-4"]);
    add_story(&app, "Story-5", "Inc-1");
    accept(&app, "Story-5", "passed");
    for story in [
        "Story-1", "Story-2", "Story-3", "Story-4", "Story-5", "Story-99",
    ] {
        for result in ["passed", "failed"] {
            change_refused(
                &app,
                &["acceptance", "record", "--story", story, "--result", result],
            );
        }
    }
    add_story(&app, "Story-6", "Inc-1");
    add_task(&app, "Task-6", "Story-6", &[]);
    for result in ["passed", "failed"] {
        change_refused(
            &app,
            &[
                "acceptance",
                "record",
                "--story",
                "Story-6",
                "--result",
                result,
            ],
        );
    }
}

#[test]
fn wfst_fr_00081_new_task_sets_acceptance_pending() {
    let app = named("fr81_new_task");
    finish(&app, "Task-1");
    accept(&app, "Story-1", "passed");
    assert_eq!(story_state(&app, "Story-1"), "done");
    add_task(&app, "Task-2", "Story-1", &[]);
    assert_eq!(story_field(&app, "Story-1", "Acceptance"), ["pending"]);
    assert_eq!(story_state(&app, "Story-1"), "in-progress");
    assert_eq!(report_line(&app, "Inc-1"), "- Inc-1: not done");
}

#[test]
fn wfst_fr_00020_wfst_fr_00085_defer_retires_open_tasks_and_clears_increment() {
    let app = named("fr20_defer");
    add_task(&app, "Task-2", "Story-1", &[]);
    add_task(&app, "Task-3", "Story-1", &[]);
    add_task(&app, "Task-4", "Story-1", &[]);
    finish(&app, "Task-1");
    to(&app, "Task-2", "in-progress");
    to(&app, "Task-2", "verified");
    to(&app, "Task-3", "waiting");
    app.change(&["story", "defer", "--id", "Story-1"]);
    assert_eq!(task_state(&app, "Task-1"), "done");
    for task in ["Task-2", "Task-3", "Task-4"] {
        assert_eq!(task_state(&app, task), "retired", "{task}");
    }
    assert_eq!(story_field(&app, "Story-1", "Increment"), ["none"]);
    assert!(report_line(&app, "Story-1").contains("no increment"));
}

#[test]
fn wfst_fr_00031_defer_refused_for_deferred_retired_or_unknown_story() {
    let app = named("fr31_defer_refused");
    add_story(&app, "Story-2", "Inc-1");
    app.change(&["story", "defer", "--id", "Story-1"]);
    app.change(&["story", "retire", "--id", "Story-2"]);
    for story in ["Story-1", "Story-2", "Story-99"] {
        change_refused(&app, &["story", "defer", "--id", story]);
    }
}

#[test]
fn wfst_fr_00033_wfst_fr_00034_wfst_fr_00080_retire_from_every_state_once() {
    let app = named("fr33_retire");
    let cases = [
        "Story-2", "Story-3", "Story-4", "Story-5", "Story-6", "Story-7",
    ];
    for (n, story) in cases.iter().enumerate() {
        add_story(&app, story, "Inc-1");
        add_task(&app, &format!("Task-{}", n + 2), story, &[]);
    }
    add_task(&app, "Task-8", "Story-3", &[]);
    finish(&app, "Task-8");
    to(&app, "Task-3", "in-progress");
    to(&app, "Task-4", "waiting");
    finish(&app, "Task-5");
    finish(&app, "Task-6");
    accept(&app, "Story-6", "passed");
    app.change(&["story", "defer", "--id", "Story-7"]);
    let before = [
        "planned",
        "in-progress",
        "waiting",
        "ready-for-acceptance",
        "done",
        "deferred",
    ];
    for (story, state) in cases.iter().zip(before) {
        assert_eq!(story_state(&app, story), state, "{story}");
        app.change(&["story", "retire", "--id", story]);
        assert_eq!(story_state(&app, story), "retired", "{story}");
        change_refused(&app, &["story", "retire", "--id", story]);
    }
    for task in ["Task-2", "Task-3", "Task-4"] {
        assert_eq!(task_state(&app, task), "retired", "{task}");
    }
    for task in ["Task-5", "Task-6", "Task-8"] {
        assert_eq!(task_state(&app, task), "done", "{task}");
    }
}

#[test]
fn wfst_fr_00086_wfst_fr_00087_wfst_fr_00088_wfst_fr_00091_bring_back() {
    let app = named("fr86_bring_back");
    finish(&app, "Task-1");
    accept(&app, "Story-1", "passed");
    add_story(&app, "Story-2", "Inc-1");
    app.change(&["story", "retire", "--id", "Story-2"]);
    // Not deferred: active and retired stories.
    for story in ["Story-1", "Story-2", "Story-99"] {
        change_refused(
            &app,
            &["story", "bring-back", "--id", story, "--increment", "Inc-2"],
        );
    }
    app.change(&["story", "defer", "--id", "Story-1"]);
    for args in [
        &["story", "bring-back", "--id", "Story-1"][..],
        &["story", "bring-back", "--id", "Story-1", "--increment", ""][..],
        &["story", "bring-back", "--id", "Story-1", "--increment"][..],
        &[
            "story",
            "bring-back",
            "--id",
            "Story-1",
            "--increment",
            "../Inc-2",
        ][..],
    ] {
        change_refused(&app, args);
    }
    app.change(&[
        "story",
        "bring-back",
        "--id",
        "Story-1",
        "--increment",
        "Inc-2",
    ]);
    assert_eq!(story_field(&app, "Story-1", "Increment"), ["Inc-2"]);
    assert_eq!(story_field(&app, "Story-1", "Acceptance"), ["pending"]);
    assert_eq!(story_state(&app, "Story-1"), "ready-for-acceptance");
}

#[test]
fn wfst_fr_00090_reopen_refused_for_deferred_or_retired_story() {
    let app = named("fr90_reopen");
    add_story(&app, "Story-2", "Inc-1");
    app.change(&["story", "defer", "--id", "Story-1"]);
    app.change(&["story", "retire", "--id", "Story-2"]);
    for story in ["Story-1", "Story-2", "Story-99"] {
        change_refused(&app, &["story", "reopen", "--id", story]);
        change_refused(
            &app,
            &["story", "reopen", "--id", story, "--recheck", "Req-1"],
        );
    }
}

#[test]
fn wfst_fr_00074_wfst_fr_00089_recheck_ids_are_unique_requirements() {
    let app = named("fr89_recheck");
    req(&app, "Req-2", "draft");
    finish(&app, "Task-1");
    for bad in [
        &["--recheck", "Req-1", "--recheck", "Req-1"][..],
        &["--recheck", "Req-99"][..],
        &["--recheck", "Story-1"][..],
        &["--recheck", "Task-1"][..],
        &["--recheck", "OTHER-FR-00001"][..],
        &["--recheck", "Req-1;rm"][..],
        &["--recheck", "../Req-1"][..],
        &["--recheck", ""][..],
    ] {
        let mut args = vec!["story", "reopen", "--id", "Story-1"];
        args.extend(bad);
        change_refused(&app, &args);
    }
    app.change(&[
        "story",
        "reopen",
        "--id",
        "Story-1",
        "--recheck",
        "Req-2",
        "--recheck",
        "Req-1",
    ]);
    assert_eq!(story_field(&app, "Story-1", "Re-check"), ["Req-2", "Req-1"]);
}

#[test]
fn wfst_fr_00073_repeated_story_dependency_is_refused() {
    let app = named("fr73_repeat");
    change_refused(
        &app,
        &[
            "story",
            "add",
            "--id",
            "Story-2",
            "--increment",
            "Inc-1",
            "--depends",
            "Story-1",
            "--depends",
            "Story-1",
        ],
    );
    app.change(&[
        "story",
        "add",
        "--id",
        "Story-2",
        "--increment",
        "Inc-1",
        "--depends",
        "Story-1",
    ]);
}

#[test]
fn wfst_fr_00095_retired_story_leaves_every_dependency_list() {
    let app = named("fr95_retire_deps");
    add_story(&app, "Story-2", "Inc-1");
    app.change(&[
        "story",
        "add",
        "--id",
        "Story-3",
        "--increment",
        "Inc-1",
        "--depends",
        "Story-1",
        "--depends",
        "Story-2",
    ]);
    app.change(&[
        "story",
        "add",
        "--id",
        "Story-4",
        "--increment",
        "Inc-1",
        "--depends",
        "Story-1",
    ]);
    app.change(&["story", "retire", "--id", "Story-1"]);
    assert_eq!(story_field(&app, "Story-3", "Depends on"), ["Story-2"]);
    assert!(story_field(&app, "Story-4", "Depends on").is_empty());
    assert!(!app.state_text().contains("depends=Story-1"));
}

#[test]
fn wfst_fr_00096_dependency_on_deferred_story_is_not_done() {
    let app = named("fr96_deferred_dep");
    finish(&app, "Task-1");
    accept(&app, "Story-1", "passed");
    app.change(&[
        "story",
        "add",
        "--id",
        "Story-2",
        "--increment",
        "Inc-1",
        "--depends",
        "Story-1",
    ]);
    app.change(&["story", "defer", "--id", "Story-1"]);
    let next = app.ok(&["next"]);
    assert!(!next.contains("Story acceptance: Story-2"), "{next}");
    assert!(next.contains("Story-2"), "{next}");
}

#[test]
fn wfst_fr_00045_wfst_fr_00046_wfst_fr_00047_coverage_counts_only_counted_tasks() {
    let app = named("fr45_coverage");
    for id in ["Req-2", "Req-3"] {
        req(&app, id, "draft");
        req(&app, id, "approved");
    }
    add_story(&app, "Story-2", "Inc-1");
    add_task(&app, "Task-2", "Story-2", &["Req-1"]);
    // Story-3 has a task that covers another requirement only,
    // so Story-3 does not map to Req-1.
    add_story(&app, "Story-3", "Inc-1");
    add_task(&app, "Task-3", "Story-3", &["Req-3"]);
    let line = |id: &str| report_line(&app, id);
    assert!(
        line("Req-2").starts_with("- Req-2: not implemented, not verified"),
        "{}",
        line("Req-2")
    );
    finish(&app, "Task-1");
    assert!(
        line("Req-1").starts_with("- Req-1: not implemented, not verified"),
        "{}",
        line("Req-1")
    );
    finish(&app, "Task-2");
    assert!(
        line("Req-1").starts_with("- Req-1: implemented, not verified"),
        "{}",
        line("Req-1")
    );
    accept(&app, "Story-1", "passed");
    assert!(
        line("Req-1").starts_with("- Req-1: implemented, not verified"),
        "{}",
        line("Req-1")
    );
    accept(&app, "Story-2", "passed");
    assert!(
        line("Req-1").starts_with("- Req-1: implemented, verified"),
        "{}",
        line("Req-1")
    );
    // A retired task of a new story does not count.
    add_story(&app, "Story-4", "Inc-1");
    add_task(&app, "Task-4", "Story-4", &["Req-1"]);
    assert!(
        line("Req-1").starts_with("- Req-1: not implemented, not verified"),
        "{}",
        line("Req-1")
    );
    to(&app, "Task-4", "retired");
    assert!(
        line("Req-1").starts_with("- Req-1: implemented, verified"),
        "{}",
        line("Req-1")
    );
    // A done task of a retired story does not count.
    add_story(&app, "Story-5", "Inc-1");
    add_task(&app, "Task-5", "Story-5", &["Req-1"]);
    finish(&app, "Task-5");
    assert!(
        line("Req-1").starts_with("- Req-1: implemented, not verified"),
        "{}",
        line("Req-1")
    );
    app.change(&["story", "retire", "--id", "Story-5"]);
    assert!(
        line("Req-1").starts_with("- Req-1: implemented, verified"),
        "{}",
        line("Req-1")
    );
    // A reopened mapped story removes verified.
    app.change(&["story", "reopen", "--id", "Story-2"]);
    assert!(
        line("Req-1").starts_with("- Req-1: implemented, not verified"),
        "{}",
        line("Req-1")
    );
    assert!(
        line("Req-3").starts_with("- Req-3: not implemented, not verified"),
        "{}",
        line("Req-3")
    );
}

#[test]
fn wfst_story_00003_criterion_5_wfst_fr_00050_wfst_fr_00079_statuses_stored_and_updated() {
    let app = named("c5_statuses");
    req(&app, "Req-2", "draft");
    assert!(
        app.state_text()
            .contains("requirement\tid=Req-2\tstatus=draft")
    );
    req(&app, "Req-2", "approved");
    req(&app, "Req-3", "draft");
    req(&app, "Req-3", "retired");
    app.change(&[
        "req",
        "status",
        "--id",
        "Req-1",
        "--status",
        "superseded",
        "--replaced-by",
        "Req-2",
    ]);
    let text = app.state_text();
    assert_eq!(text.matches("requirement\tid=Req-1\t").count(), 1, "{text}");
    assert!(
        text.contains("requirement\tid=Req-1\tstatus=superseded\treplaced-by=Req-2"),
        "{text}"
    );
    assert!(
        text.contains("requirement\tid=Req-2\tstatus=approved"),
        "{text}"
    );
    assert!(
        text.contains("requirement\tid=Req-3\tstatus=retired"),
        "{text}"
    );
    for bad in [
        "Draft",
        "implemented",
        "verified",
        "done",
        "",
        "approved;rm",
    ] {
        change_refused(&app, &["req", "status", "--id", "Req-4", "--status", bad]);
    }
}

#[test]
fn wfst_story_00003_criterion_5_wfst_fr_00204_disallowed_transitions_refused() {
    let app = App::new("c5_transitions");
    // Each case: the path that sets up the status, then a refused target.
    let refused_cases: [(&[&str], &str); 11] = [
        (&[], "approved"),
        (&[], "superseded"),
        (&[], "retired"),
        (&["draft"], "draft"),
        (&["draft"], "superseded"),
        (&["draft", "approved"], "approved"),
        (&["draft", "retired"], "draft"),
        (&["draft", "retired"], "approved"),
        (&["draft", "retired"], "retired"),
        (&["draft", "approved", "superseded"], "approved"),
        (&["draft", "approved", "superseded"], "draft"),
    ];
    req(&app, "Req-0", "draft");
    req(&app, "Req-0", "approved");
    for (n, (path, target)) in refused_cases.iter().enumerate() {
        let id = format!("Req-{}", n + 1);
        for status in path.iter() {
            if *status == "superseded" {
                app.change(&[
                    "req",
                    "status",
                    "--id",
                    &id,
                    "--status",
                    status,
                    "--replaced-by",
                    "Req-0",
                ]);
            } else {
                req(&app, &id, status);
            }
        }
        let mut args = vec!["req", "status", "--id", id.as_str(), "--status", target];
        if *target == "superseded" {
            args.extend(["--replaced-by", "Req-0"]);
        }
        change_refused(&app, &args);
    }
    // Every allowed transition is accepted.
    req(&app, "Req-20", "draft");
    req(&app, "Req-20", "approved");
    req(&app, "Req-20", "draft");
    req(&app, "Req-20", "approved");
    req(&app, "Req-20", "retired");
    req(&app, "Req-21", "draft");
    req(&app, "Req-21", "retired");
}

#[test]
fn wfst_fr_00051_wfst_fr_00054_task_covers_only_approved_requirements() {
    let app = named("fr51_covers");
    req(&app, "Req-2", "draft");
    req(&app, "Req-3", "draft");
    req(&app, "Req-3", "retired");
    req(&app, "Req-4", "draft");
    req(&app, "Req-4", "approved");
    app.change(&[
        "req",
        "status",
        "--id",
        "Req-4",
        "--status",
        "superseded",
        "--replaced-by",
        "Req-1",
    ]);
    for (n, covers) in [
        "Req-2", "Req-3", "Req-4", "Req-99", "Story-1", "Task-1", "../Req-1", "Req-1'--",
        "<script>",
    ]
    .iter()
    .enumerate()
    {
        let task = format!("Task-{}", n + 10);
        change_refused(
            &app,
            &[
                "task",
                "add",
                "--id",
                &task,
                "--story",
                "Story-1",
                "--kind",
                "story",
                "--increment",
                "Inc-1",
                "--covers",
                covers,
            ],
        );
    }
    change_refused(
        &app,
        &[
            "task",
            "add",
            "--id",
            "Task-30",
            "--story",
            "Story-1",
            "--kind",
            "story",
            "--increment",
            "Inc-1",
            "--covers",
            "Req-1",
            "--covers",
            "Req-2",
        ],
    );
}

#[test]
fn wfst_fr_00052_wfst_fr_00055_wfst_fr_00056_wfst_fr_00057_replacement_rules() {
    let app = named("fr52_replacement");
    req(&app, "Req-2", "draft");
    req(&app, "Req-3", "draft");
    req(&app, "Req-3", "retired");
    req(&app, "Req-4", "draft");
    req(&app, "Req-4", "approved");
    let supersede = |by: &str| {
        vec![
            "req",
            "status",
            "--id",
            "Req-1",
            "--status",
            "superseded",
            "--replaced-by",
            by,
        ]
        .into_iter()
        .map(ToOwned::to_owned)
        .collect::<Vec<String>>()
    };
    for by in [
        "Req-1", "Req-2", "Req-3", "Req-99", "Story-1", "", "../Req-4",
    ] {
        let args = supersede(by);
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        change_refused(&app, &args);
    }
    change_refused(
        &app,
        &["req", "status", "--id", "Req-1", "--status", "superseded"],
    );
    for status in ["draft", "approved", "retired"] {
        change_refused(
            &app,
            &[
                "req",
                "status",
                "--id",
                "Req-4",
                "--status",
                status,
                "--replaced-by",
                "Req-1",
            ],
        );
    }
    change_refused(
        &app,
        &[
            "req",
            "status",
            "--id",
            "Req-5",
            "--status",
            "draft",
            "--replaced-by",
            "Req-1",
        ],
    );
    let args = supersede("Req-4");
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    app.change(&args);
    assert!(
        app.state_text()
            .contains("requirement\tid=Req-1\tstatus=superseded\treplaced-by=Req-4")
    );
}

#[test]
fn wfst_ar_00055_unknown_words_and_stray_arguments_are_refused() {
    let app = named("ar55_stray");
    let state_before = app.state_text();
    for args in [
        &["Story", "show", "--id", "Story-1"][..],
        &["story", "Show", "--id", "Story-1"][..],
        &["story", "--id", "Story-1"][..],
        &["story", "show", "Story-1"][..],
        &["story", "show", "--id", "Story-1", "Story-2"][..],
        &["story", "show", "--id", "Story-1", ""][..],
        &["story", "show", "--id=Story-1"][..],
        &["story", "show", "--id", "Story-1", "-x"][..],
        &["stories", "show", "--id", "Story-1"][..],
        &[
            "story",
            "defer",
            "--id",
            "Story-1",
            "--request",
            "Probe-1",
            "now",
        ][..],
        &[
            "story",
            "add",
            "--id",
            "Story-2",
            "--increment",
            "Inc-1",
            "--depends",
            "Story-1",
            "Story-3",
            "--request",
            "Probe-2",
        ][..],
        &[
            "req",
            "status",
            "--id",
            "Req-2",
            "draft",
            "--status",
            "draft",
            "--request",
            "Probe-3",
        ][..],
        &[
            "acceptance",
            "record",
            "--story",
            "Story-1",
            "passed",
            "--result",
            "passed",
            "--request",
            "Probe-4",
        ][..],
    ] {
        refused(&app, args);
    }
    assert_eq!(app.state_text(), state_before);
}

#[test]
fn wfst_ar_00093_every_changing_command_is_offered_and_known() {
    let app = named("ar93_offered");
    let help = String::from_utf8(
        std::process::Command::new(env!("CARGO_BIN_EXE_planstatemachine"))
            .current_dir(&app.root)
            .arg("help")
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap();
    for command in CHANGE_COMMANDS {
        assert!(
            help.contains(&format!("planstatemachine {command} --app")),
            "{command} not offered"
        );
        // A known command with missing flags is refused for the flags, not as unknown.
        let mut args: Vec<&str> = command.split(' ').collect();
        args.extend(["--request", "Probe-known"]);
        let outcome = app.run(&args);
        assert_eq!(outcome.exit, 4, "{command}");
        assert!(
            !outcome.stderr.to_lowercase().contains("unknown command"),
            "{command}: {}",
            outcome.stderr
        );
    }
}

#[test]
fn wfst_story_00003_security_wrong_caller_cannot_change_derived_inputs() {
    let app = named("sec_wrong_caller");
    finish(&app, "Task-1");
    for by in [
        "developer",
        "tester",
        "reviewer",
        "Planner",
        "planner;id",
        "",
    ] {
        for args in [
            &[
                "acceptance",
                "record",
                "--story",
                "Story-1",
                "--result",
                "passed",
                "--by",
                by,
            ][..],
            &["story", "retire", "--id", "Story-1", "--by", by][..],
            &["story", "reopen", "--id", "Story-1", "--by", by][..],
            &[
                "req", "status", "--id", "Req-1", "--status", "retired", "--by", by,
            ][..],
        ] {
            change_refused(&app, args);
        }
    }
    assert_eq!(story_state(&app, "Story-1"), "ready-for-acceptance");
}

#[test]
fn wfst_story_00003_security_injection_in_ids_is_refused_without_files() {
    let app = named("sec_injection");
    let tree = app.tree();
    for bad in [
        "../../etc/passwd",
        "Story-1; rm -rf /",
        "$(id)",
        "Story-1\nstory\tid=Story-9",
        "<script>alert(1)</script>",
        "Story-1' OR '1'='1",
    ] {
        change_refused(&app, &["story", "add", "--id", bad, "--increment", "Inc-1"]);
        change_refused(&app, &["story", "retire", "--id", bad]);
        change_refused(&app, &["req", "status", "--id", bad, "--status", "draft"]);
        change_refused(
            &app,
            &["acceptance", "record", "--story", bad, "--result", "passed"],
        );
        let outcome = app.run(&["story", "show", "--id", bad]);
        assert_eq!(outcome.exit, 4, "{bad:?}");
        assert!(
            !outcome.stderr.contains('\n') || outcome.stderr.lines().count() == 1,
            "{bad:?}: {}",
            outcome.stderr
        );
    }
    assert_eq!(app.tree(), tree);
}
