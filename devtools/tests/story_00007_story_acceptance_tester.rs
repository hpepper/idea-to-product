//! Tester story acceptance cases of WFST-STORY-00007.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`: WFST-TR-00081,
//! and the re-check requirements WFST-AR-00157 to WFST-AR-00160.
//! Story: WFST-STORY-00007-Criterion-1.
//!
//! The scenario tests of `tests/scenarios.rs` for h, m, o, and z10 check the next work answer
//! only in the output of the state changes; the scenario table also names `next` for them,
//! so these tests run the `next` command itself along the same path.
//! The re-check tests run the output order and the coverage line along a scenario path.
//! All data is synthetic.

mod cli_support;

use std::fs;

use cli_support::{App, approved_plan};

fn state(app: &App, task: &str, to: &str) -> String {
    app.change(&["task", "state", "--id", task, "--to", to])
}

fn finish(app: &App, task: &str) -> String {
    state(app, task, "in-progress");
    state(app, task, "verified");
    state(app, task, "done")
}

fn task_add(app: &App, task: &str, kind: &str, covers: &[&str]) -> String {
    let mut args = vec![
        "task",
        "add",
        "--id",
        task,
        "--story",
        "Story-1",
        "--kind",
        kind,
        "--increment",
        "Inc-1",
        "--done-when",
        "Criterion-1",
    ];
    for requirement in covers {
        args.extend(["--covers", requirement]);
    }
    app.change(&args)
}

fn answer(app: &App, item: &str, text: &str) -> String {
    app.change(&[
        "answer",
        "record",
        "--item",
        item,
        "--agent",
        "orchestrator",
        "--question",
        "How should work continue?",
        "--answer",
        text,
    ])
}

fn acceptance(app: &App, result: &str) -> String {
    app.change(&[
        "acceptance",
        "record",
        "--story",
        "Story-1",
        "--result",
        result,
    ])
}

fn req(app: &App, requirement: &str, status: &str) -> String {
    app.change(&["req", "status", "--id", requirement, "--status", status])
}

/// After each state change of the path, the `next` command gives the same answer
/// that the change printed, so a new session continues where the change left off.
fn assert_next_matches(app: &App, change_output: &str) {
    assert_eq!(app.ok(&["next"]), change_output);
}

#[test]
fn wfst_tr_00081_scenario_h_next_asks_failed_acceptance_question_and_resets() {
    let app = App::new("story7_scenario_h");
    approved_plan(&app);
    finish(&app, "Task-1");
    for round in 1..=2 {
        let output = acceptance(&app, "failed");
        assert_next_matches(&app, &output);
        assert_eq!(output, "Story acceptance: Story-1\n", "round {round}");
        let defect = format!("Task-D{round}");
        let output = task_add(&app, &defect, "defect", &[]);
        assert_eq!(
            app.ok(&["next"]),
            format!("Hand off to developer: {defect}\n")
        );
        assert_next_matches(&app, &output);
        assert_next_matches(&app, &finish(&app, &defect));
    }
    let output = acceptance(&app, "failed");
    assert!(
        output.starts_with("Ask product owner: failed acceptance\n"),
        "{output}"
    );
    assert_next_matches(&app, &output);
    // An answer to another question about the story leaves the counter unchanged.
    app.change(&[
        "question",
        "add",
        "--id",
        "Q-1",
        "--item",
        "Story-1",
        "--text",
        "Other?",
        "--option",
        "yes",
        "--default",
        "yes",
    ]);
    app.change(&[
        "answer",
        "record",
        "--item",
        "Story-1",
        "--agent",
        "planner",
        "--question",
        "Other?",
        "--answer",
        "Yes.",
        "--question-id",
        "Q-1",
    ]);
    assert!(
        app.ok(&["next"])
            .starts_with("Ask product owner: failed acceptance\n")
    );
    // The answer without a question ID resets the counter, WFST-FR-00199.
    let output = answer(&app, "Story-1", "Continue.");
    assert_eq!(output, "Story acceptance: Story-1\n");
    assert_next_matches(&app, &output);
    assert!(
        app.ok(&["story", "show", "--id", "Story-1"])
            .contains("Failed acceptance passes: 0\n")
    );
}

#[test]
fn wfst_tr_00081_scenario_m_next_names_acceptance_of_story_without_tasks() {
    let app = App::new("story7_scenario_m");
    app.change(&[
        "answer",
        "record",
        "--item",
        "plan",
        "--agent",
        "orchestrator",
        "--question",
        "Approve?",
        "--answer",
        "Yes.",
        "--approves-plan",
    ]);
    app.change(&["story", "add", "--id", "Story-1", "--increment", "Inc-1"]);
    assert_eq!(app.ok(&["next"]), "Story acceptance: Story-1\n");
    acceptance(&app, "passed");
    assert_eq!(app.ok(&["next"]), "Plan complete\n");
}

#[test]
fn wfst_tr_00081_scenario_o_next_after_change_request_during_acceptance_pass() {
    let keep = App::new("story7_scenario_o_keep");
    approved_plan(&keep);
    finish(&keep, "Task-1");
    answer(&keep, "Story-1", "Apply; no new task.");
    assert_eq!(keep.ok(&["next"]), "Story acceptance: Story-1\n");

    let add = App::new("story7_scenario_o_add");
    approved_plan(&add);
    finish(&add, "Task-1");
    answer(&add, "Story-1", "Apply; add a task.");
    task_add(&add, "Task-2", "rework", &["Req-1"]);
    assert_eq!(add.ok(&["next"]), "Hand off to developer: Task-2\n");
    // The story is no longer ready for acceptance, so the pass result is refused.
    add.refused(
        &[
            "acceptance",
            "record",
            "--story",
            "Story-1",
            "--result",
            "passed",
            "--request",
            "Probe-1",
        ],
        409,
    );
}

#[test]
fn wfst_tr_00081_scenario_z10_next_restarts_replanned_verified_task() {
    let app = App::new("story7_scenario_z10");
    approved_plan(&app);
    state(&app, "Task-1", "in-progress");
    state(&app, "Task-1", "verified");
    assert_eq!(app.ok(&["next"]), "Hand off to tester: Task-1\n");
    answer(&app, "Task-1", "Apply and approve the change.");
    req(&app, "Req-2", "draft");
    req(&app, "Req-2", "approved");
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
    app.change(&[
        "task",
        "update",
        "--id",
        "Task-1",
        "--covers",
        "Req-2",
        "--done-when",
        "Criterion-2",
    ]);
    state(&app, "Task-1", "planned");
    assert_eq!(app.ok(&["next"]), "Hand off to developer: Task-1\n");
}

/// WFST-AR-00159 and WFST-AR-00160 along the end of scenario b:
/// no result line, then the gate lines in order, then the next work answer;
/// and a command with a result line puts the result line first.
#[test]
fn wfst_ar_00159_wfst_ar_00160_gate_lines_between_result_and_next_work() {
    let app = App::new("story7_output_order");
    approved_plan(&app);
    assert_eq!(finish(&app, "Task-1"), "Story acceptance: Story-1\n");
    assert_eq!(
        acceptance(&app, "passed"),
        "Story done: Story-1\nIncrement done: Inc-1\nPlan complete\n"
    );
    let output = app.change(&[
        "finding",
        "record",
        "--agent",
        "tester",
        "--item",
        "Story-1",
        "--location",
        "src/synthetic.rs, fn parse",
        "--text",
        "Synthetic finding",
    ]);
    let lines: Vec<&str> = output.lines().collect();
    assert_eq!(lines.len(), 2, "{output}");
    assert!(lines[0].starts_with("Finding: Finding-1\t"), "{output}");
    assert_eq!(lines[1], "Plan complete");
}

/// WFST-AR-00157 and WFST-AR-00158 along scenario z11:
/// the rework task added later covers the new requirement beside the task it re-plans.
#[test]
fn wfst_ar_00157_wfst_ar_00158_coverage_line_along_scenario_z11() {
    let app = App::new("story7_coverage");
    approved_plan(&app);
    req(&app, "Req-2", "draft");
    req(&app, "Req-2", "approved");
    task_add(&app, "Task-3", "story", &["Req-2"]);
    task_add(&app, "Task-2", "rework", &["Req-1", "Req-2"]);
    state(&app, "Task-3", "in-progress");
    let report = fs::read_to_string(app.report()).unwrap();
    let coverage: Vec<&str> = report
        .lines()
        .skip_while(|line| *line != "## Requirement Coverage")
        .skip(1)
        .take_while(|line| !line.starts_with("## "))
        .filter(|line| !line.is_empty())
        .collect();
    assert_eq!(
        coverage,
        [
            "- Req-1: not implemented, not verified, covering tasks Task-1 planned, Task-2 planned",
            "- Req-2: not implemented, not verified, covering tasks Task-3 in-progress, Task-2 planned",
        ],
        "{report}"
    );
}
