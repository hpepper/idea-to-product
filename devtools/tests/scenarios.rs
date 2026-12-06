//! Scenario tests, WFST-TR-00081,
//! of the scenario table in `devtools/docs/proposed_statemachine_draft.md`.
//!
//! Each test drives the tool through `devtools::cli::run`,
//! along the tool part of the expected path of one scenario:
//! state changes, `next` answers, gate lines, refusals, and request replays.
//! Agent steps of the path are not tested; the test sends what the agent would send.
//!
//! Each test name starts with `scenario_<id>_`;
//! `tests/scenario_table.rs` fails for each scenario with a tool command
//! that no test names, WFST-TR-00144.
//!
//! All data is synthetic.

mod cli_support;

use cli_support::{App, approved_plan};

const R: &str = "--request";

fn task_add(app: &App, task: &str, story: &str, kind: &str, covers: &[&str]) -> String {
    let mut args = vec![
        "task",
        "add",
        "--id",
        task,
        "--story",
        story,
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

fn state(app: &App, task: &str, to: &str) -> String {
    app.change(&["task", "state", "--id", task, "--to", to])
}

/// Moves a planned task through in progress and verified to done,
/// and returns the last output.
fn finish(app: &App, task: &str) -> String {
    state(app, task, "in-progress");
    state(app, task, "verified");
    state(app, task, "done")
}

fn acceptance(app: &App, story: &str, result: &str) -> String {
    app.change(&["acceptance", "record", "--story", story, "--result", result])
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

fn answer_question(app: &App, item: &str, question: &str, text: &str) -> String {
    app.change(&[
        "answer",
        "record",
        "--item",
        item,
        "--agent",
        "planner",
        "--question",
        "Planner question?",
        "--answer",
        text,
        "--question-id",
        question,
    ])
}

fn ask(app: &App, question: &str, item: &str, options: &[&str]) -> String {
    let mut args = vec![
        "question",
        "add",
        "--id",
        question,
        "--item",
        item,
        "--text",
        "Planner question?",
    ];
    for option in options {
        args.extend(["--option", option]);
    }
    args.extend(["--default", options[0]]);
    app.change(&args)
}

fn req(app: &App, requirement: &str, status: &str) -> String {
    app.change(&["req", "status", "--id", requirement, "--status", status])
}

fn story_state(app: &App, story: &str) -> String {
    let shown = app.ok(&["story", "show", "--id", story]);
    shown
        .lines()
        .find_map(|line| line.strip_prefix("State: "))
        .unwrap()
        .to_owned()
}

fn task_state(app: &App, task: &str) -> String {
    let shown = app.ok(&["task", "show", "--id", task]);
    shown
        .lines()
        .find_map(|line| line.strip_prefix("State: "))
        .unwrap()
        .to_owned()
}

#[test]
fn scenario_a_new_application_to_first_increment_done_with_plan_approval() {
    let app = App::new("scenario_a");
    req(&app, "Req-1", "draft");
    req(&app, "Req-1", "approved");
    app.change(&["story", "add", "--id", "Story-1", "--increment", "Inc-1"]);
    let output = task_add(&app, "Task-1", "Story-1", "story", &["Req-1"]);
    assert!(
        output.starts_with("Ask product owner: plan approval\n"),
        "{output}"
    );
    assert!(
        app.ok(&["next"])
            .starts_with("Ask product owner: plan approval\n")
    );
    app.refused(
        &[
            "task",
            "state",
            "--id",
            "Task-1",
            "--to",
            "in-progress",
            R,
            "Probe-1",
        ],
        409,
    );
    let output = app.change(&[
        "answer",
        "record",
        "--item",
        "plan",
        "--agent",
        "orchestrator",
        "--question",
        "Approve the plan?",
        "--answer",
        "Approved.",
        "--approves-plan",
    ]);
    assert_eq!(output, "Hand off to developer: Task-1\n");
    assert_eq!(
        state(&app, "Task-1", "in-progress"),
        "Hand off to developer: Task-1\n"
    );
    assert_eq!(
        state(&app, "Task-1", "verified"),
        "Hand off to tester: Task-1\n"
    );
    assert_eq!(state(&app, "Task-1", "done"), "Story acceptance: Story-1\n");
    assert_eq!(
        acceptance(&app, "Story-1", "passed"),
        "Story done: Story-1\nIncrement done: Inc-1\nPlan complete\n"
    );
    let report = app.ok(&["report"]);
    assert!(
        report.contains("- Req-1: implemented, verified"),
        "{report}"
    );
}

#[test]
fn scenario_b_story_with_three_tasks_normal_path() {
    let app = App::new("scenario_b");
    approved_plan(&app);
    task_add(&app, "Task-2", "Story-1", "story", &["Req-1"]);
    task_add(&app, "Task-3", "Story-1", "story", &["Req-1"]);
    for task in ["Task-1", "Task-2"] {
        assert_eq!(
            app.ok(&["next"]),
            format!("Hand off to developer: {task}\n")
        );
        let output = finish(&app, task);
        assert!(!output.contains("Story done"), "{output}");
        assert_eq!(story_state(&app, "Story-1"), "in-progress");
    }
    assert_eq!(finish(&app, "Task-3"), "Story acceptance: Story-1\n");
    assert_eq!(story_state(&app, "Story-1"), "ready-for-acceptance");
    assert_eq!(
        acceptance(&app, "Story-1", "passed"),
        "Story done: Story-1\nIncrement done: Inc-1\nPlan complete\n"
    );
}

#[test]
fn scenario_c_tester_defect_and_reviewer_rounds() {
    let app = App::new("scenario_c");
    approved_plan(&app);
    state(&app, "Task-1", "in-progress");
    // A tester defect keeps the task in progress,
    // and records the defect as an open finding.
    let output = app.change(&[
        "task",
        "update",
        "--id",
        "Task-1",
        "--finding",
        "Tester defect one",
    ]);
    assert_eq!(output, "Hand off to developer: Task-1\n");
    assert_eq!(task_state(&app, "Task-1"), "in-progress");
    // The restarted developer sees the defect.
    assert_eq!(app.ok(&["next"]), "Hand off to developer: Task-1\n");
    let shown = app.ok(&["task", "show", "--id", "Task-1"]);
    assert!(
        shown.contains("Open review finding: Tester defect one\n"),
        "{shown}"
    );
    // The fix clears the finding on the way to verified.
    let output = app.change(&[
        "task",
        "state",
        "--id",
        "Task-1",
        "--to",
        "verified",
        "--clear-findings",
    ]);
    assert_eq!(output, "Hand off to tester: Task-1\n");
    // A reviewer code round with findings sets verified back to in progress.
    let output = app.change(&[
        "task",
        "state",
        "--id",
        "Task-1",
        "--to",
        "in-progress",
        "--finding",
        "Reviewer finding one",
    ]);
    assert_eq!(output, "Hand off to developer: Task-1\n");
    assert!(
        app.ok(&["task", "show", "--id", "Task-1"])
            .contains("Open review finding: Reviewer finding one\n")
    );
    app.change(&[
        "task",
        "state",
        "--id",
        "Task-1",
        "--to",
        "verified",
        "--clear-findings",
    ]);
    // A test-only round records its finding and keeps the task verified.
    let output = app.change(&[
        "task",
        "update",
        "--id",
        "Task-1",
        "--finding",
        "Test-only finding",
    ]);
    assert_eq!(output, "Hand off to tester: Task-1\n");
    assert_eq!(task_state(&app, "Task-1"), "verified");
    assert_eq!(app.ok(&["next"]), "Hand off to tester: Task-1\n");
    assert!(
        app.ok(&["task", "show", "--id", "Task-1"])
            .contains("Open review finding: Test-only finding\n")
    );
    // A product defect in the test-only round sets verified to in progress.
    let output = app.change(&[
        "task",
        "state",
        "--id",
        "Task-1",
        "--to",
        "in-progress",
        "--finding",
        "Product defect in a test-only round",
    ]);
    assert_eq!(output, "Hand off to developer: Task-1\n");
}

#[test]
fn scenario_d_change_request_applied_replan_restarts_task_in_progress() {
    let app = App::new("scenario_d");
    approved_plan(&app);
    state(&app, "Task-1", "in-progress");
    answer(&app, "Task-1", "Apply the change request.");
    app.change(&[
        "task",
        "update",
        "--id",
        "Task-1",
        "--done-when",
        "Criterion-2",
    ]);
    assert_eq!(
        state(&app, "Task-1", "planned"),
        "Hand off to developer: Task-1\n"
    );
    let shown = app.ok(&["task", "show", "--id", "Task-1"]);
    assert!(shown.contains("State: planned\n"), "{shown}");
    assert!(
        shown.contains("Done when: Criterion-2\n") && !shown.contains("Criterion-1"),
        "{shown}"
    );
    assert_eq!(app.ok(&["next"]), "Hand off to developer: Task-1\n");
    state(&app, "Task-1", "in-progress");
}

#[test]
fn scenario_e_change_request_rejected_answer_is_binding() {
    let app = App::new("scenario_e");
    approved_plan(&app);
    state(&app, "Task-1", "in-progress");
    answer(&app, "Task-1", "Rejected: keep the requirement as written.");
    let found = app.ok(&["answer", "find", "--item", "Task-1"]);
    assert!(
        found.contains("text: Rejected: keep the requirement as written."),
        "{found}"
    );
    assert_eq!(app.ok(&["next"]), "Hand off to developer: Task-1\n");
}

#[test]
fn scenario_f_requirement_change_reaches_done_story_through_shared_interface() {
    let app = App::new("scenario_f");
    approved_plan(&app);
    req(&app, "Req-2", "draft");
    req(&app, "Req-2", "approved");
    finish(&app, "Task-1");
    acceptance(&app, "Story-1", "passed");
    let output = app.change(&["story", "reopen", "--id", "Story-1", "--recheck", "Req-2"]);
    assert_eq!(output, "Story acceptance: Story-1\nRe-check: Req-2\n");
    assert_eq!(app.ok(&["next"]), output);
    assert_eq!(
        acceptance(&app, "Story-1", "passed"),
        "Story done: Story-1\nIncrement done: Inc-1\nPlan complete\n"
    );
    assert!(
        !app.ok(&["story", "show", "--id", "Story-1"])
            .contains("Re-check")
    );
}

#[test]
fn scenario_g_retired_story_with_changed_files_gets_a_cleanup_task() {
    let app = App::new("scenario_g");
    approved_plan(&app);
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
        "--depends",
        "Task-1",
    ]);
    app.change(&[
        "task",
        "state",
        "--id",
        "Task-1",
        "--to",
        "in-progress",
        "--changed-file",
        "src/a.rs",
        "--summary",
        "Adds a",
    ]);
    app.change(&["story", "retire", "--id", "Story-1"]);
    assert_eq!(task_state(&app, "Task-1"), "retired");
    // The dependent task of the active story is free again.
    assert!(
        !app.ok(&["task", "show", "--id", "Task-2"])
            .contains("Depends on")
    );
    ask(
        &app,
        "Q-1",
        "Story-1",
        &["cleanup in Story-2", "no cleanup"],
    );
    assert!(
        app.ok(&["next"])
            .starts_with("Ask product owner: pending questions\n")
    );
    answer_question(&app, "Story-1", "Q-1", "Cleanup in Story-2.");
    app.change(&[
        "task",
        "add",
        "--id",
        "Task-3",
        "--story",
        "Story-2",
        "--kind",
        "cleanup",
        "--increment",
        "Inc-1",
        "--done-when",
        "AC-absent-1",
    ]);
    assert_eq!(app.ok(&["next"]), "Hand off to developer: Task-2\n");
    finish(&app, "Task-2");
    assert_eq!(app.ok(&["next"]), "Hand off to developer: Task-3\n");
}

#[test]
fn scenario_h_acceptance_fails_three_times_and_product_owner_continues() {
    let app = App::new("scenario_h");
    approved_plan(&app);
    finish(&app, "Task-1");
    for round in 1..=3 {
        let output = acceptance(&app, "Story-1", "failed");
        if round < 3 {
            assert_eq!(output, "Story acceptance: Story-1\n", "round {round}");
            let defect = format!("Task-D{round}");
            let output = task_add(&app, &defect, "Story-1", "defect", &[]);
            assert_eq!(output, format!("Hand off to developer: {defect}\n"));
            assert_eq!(finish(&app, &defect), "Story acceptance: Story-1\n");
        } else {
            assert_eq!(
                output,
                "Ask product owner: failed acceptance\nQuestion: none\titem: Story-1\t\
                 failed-passes: 3\ttext: Story Story-1 failed acceptance 3 times. \
                 How should work continue?\toption: continue\toption: wait\toption: stop\t\
                 default: continue\n"
            );
        }
    }
    assert!(
        app.ok(&["story", "show", "--id", "Story-1"])
            .contains("Failed acceptance passes: 3\n")
    );
    let output = answer(&app, "Story-1", "Continue.");
    assert_eq!(output, "Story acceptance: Story-1\n");
    assert!(
        app.ok(&["story", "show", "--id", "Story-1"])
            .contains("Failed acceptance passes: 0\n")
    );
    task_add(&app, "Task-D3", "Story-1", "defect", &[]);
    finish(&app, "Task-D3");
    assert_eq!(
        acceptance(&app, "Story-1", "passed"),
        "Story done: Story-1\nIncrement done: Inc-1\nPlan complete\n"
    );
}

#[test]
fn scenario_i1_session_ends_with_task_in_progress() {
    let app = App::new("scenario_i1");
    approved_plan(&app);
    state(&app, "Task-1", "in-progress");
    state(&app, "Task-1", "verified");
    // A reviewer round sends the task back with a finding.
    app.change(&[
        "task",
        "state",
        "--id",
        "Task-1",
        "--to",
        "in-progress",
        "--finding",
        "Reviewer finding one",
    ]);
    // A tester round on the task in progress adds its defect;
    // the list replaces the old one,
    // so the tester sends every finding that is still open.
    app.change(&[
        "task",
        "update",
        "--id",
        "Task-1",
        "--finding",
        "Reviewer finding one",
        "--finding",
        "Tester defect two",
    ]);
    // A new session is a new invocation on the same files.
    assert_eq!(app.ok(&["next"]), "Hand off to developer: Task-1\n");
    let shown = app.ok(&["task", "show", "--id", "Task-1"]);
    assert!(shown.contains("State: in-progress\n"), "{shown}");
    assert!(
        shown.contains(
            "Open review finding: Reviewer finding one\nOpen review finding: Tester defect two\n"
        ),
        "{shown}"
    );
}

#[test]
fn scenario_i2_session_ends_with_task_verified() {
    let app = App::new("scenario_i2");
    approved_plan(&app);
    state(&app, "Task-1", "in-progress");
    app.change(&[
        "task",
        "state",
        "--id",
        "Task-1",
        "--to",
        "verified",
        "--changed-file",
        "src/a.rs",
        "--summary",
        "Adds the parser",
        "--changed-file",
        "tests/a.rs",
        "--summary",
        "Tests the parser",
    ]);
    assert_eq!(app.ok(&["next"]), "Hand off to tester: Task-1\n");
    let shown = app.ok(&["task", "show", "--id", "Task-1"]);
    assert!(
        shown.contains(
            "Changed file: src/a.rs\tsummary: Adds the parser\n\
             Changed file: tests/a.rs\tsummary: Tests the parser\n"
        ),
        "{shown}"
    );
}

#[test]
fn scenario_i3_session_ends_with_pending_planner_question() {
    let app = App::new("scenario_i3");
    approved_plan(&app);
    ask(&app, "Q-1", "Task-1", &["split", "keep"]);
    let listed = app.ok(&["question", "list"]);
    assert_eq!(
        listed,
        "Question: Q-1\titem: Task-1\ttext: Planner question?\toption: split\t\
         option: keep\tdefault: split\n"
    );
    let next = app.ok(&["next"]);
    assert_eq!(
        next,
        format!("Ask product owner: pending questions\n{listed}")
    );
    assert_eq!(
        answer_question(&app, "Task-1", "Q-1", "Keep."),
        "Hand off to developer: Task-1\n"
    );
    assert_eq!(app.ok(&["question", "list"]), "Questions: none\n");
}

#[test]
fn scenario_j_developer_blocked_and_product_owner_continues() {
    let app = App::new("scenario_j");
    approved_plan(&app);
    state(&app, "Task-1", "in-progress");
    let output = answer(&app, "Task-1", "Continue with the default.");
    assert_eq!(output, "Hand off to developer: Task-1\n");
    assert_eq!(task_state(&app, "Task-1"), "in-progress");
}

#[test]
fn scenario_k_trivial_bug_against_a_done_story() {
    let app = App::new("scenario_k");
    approved_plan(&app);
    finish(&app, "Task-1");
    acceptance(&app, "Story-1", "passed");
    task_add(&app, "Task-2", "Story-1", "defect", &[]);
    assert_eq!(story_state(&app, "Story-1"), "in-progress");
    assert!(
        app.ok(&["story", "show", "--id", "Story-1"])
            .contains("Acceptance: pending\n")
    );
    assert!(app.ok(&["report"]).contains("- Inc-1: not done"));
    let output = ask(&app, "Q-1", "Task-2", &["approve", "reject"]);
    assert!(
        output.starts_with("Ask product owner: pending questions\nQuestion: Q-1"),
        "{output}"
    );
    assert_eq!(
        answer_question(&app, "Task-2", "Q-1", "Approve."),
        "Hand off to developer: Task-2\n"
    );
}

#[test]
fn scenario_l_story_flagged_as_traceability_gap_is_deferred() {
    let app = App::new("scenario_l");
    approved_plan(&app);
    app.change(&["story", "add", "--id", "Story-2", "--increment", "Inc-1"]);
    task_add(&app, "Task-2", "Story-2", "story", &[]);
    ask(&app, "Q-1", "Story-2", &["defer", "send back"]);
    // The planner asks once: a second question with the same ID is refused.
    app.refused(
        &[
            "question",
            "add",
            "--id",
            "Q-1",
            "--item",
            "Story-2",
            "--text",
            "Again?",
            "--option",
            "defer",
            "--default",
            "defer",
            R,
            "Probe-1",
        ],
        409,
    );
    answer_question(&app, "Story-2", "Q-1", "Defer.");
    app.change(&["story", "defer", "--id", "Story-2"]);
    assert_eq!(story_state(&app, "Story-2"), "deferred");
    assert_eq!(task_state(&app, "Task-2"), "retired");
    assert_eq!(app.ok(&["next"]), "Hand off to developer: Task-1\n");
}

#[test]
fn scenario_m_story_already_satisfied_by_existing_code() {
    let app = App::new("scenario_m");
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
    let output = app.change(&["story", "add", "--id", "Story-1", "--increment", "Inc-1"]);
    assert_eq!(output, "Story acceptance: Story-1\n");
    assert_eq!(story_state(&app, "Story-1"), "ready-for-acceptance");
    assert_eq!(
        acceptance(&app, "Story-1", "passed"),
        "Story done: Story-1\nIncrement done: Inc-1\nPlan complete\n"
    );
}

#[test]
fn scenario_n_first_session_migrates_an_existing_plan() {
    let app = App::new("scenario_n");
    // A small import that the planner prepared from an existing plan:
    // one done task, and three tasks that wait with the reasons the plan recorded.
    let rec = |fields: &[&str]| fields.join("\t");
    let lines = [
        "planstatemachine-state 1".to_owned(),
        rec(&["increment", "id=Inc-1"]),
        rec(&[
            "story",
            "id=Story-1",
            "increment=Inc-1",
            "placement=active",
            "acceptance=pending",
            "failed=0",
        ]),
        rec(&[
            "story",
            "id=Story-2",
            "increment=Inc-1",
            "placement=active",
            "acceptance=pending",
            "failed=0",
        ]),
        rec(&[
            "task",
            "id=Task-47",
            "story=Story-1",
            "kind=story",
            "increment=Inc-1",
            "state=done",
        ]),
        rec(&[
            "task",
            "id=Task-48",
            "story=Story-1",
            "kind=story",
            "increment=Inc-1",
            "depends=Task-47",
            "state=waiting",
            "wait=Waits for the font license",
        ]),
        rec(&[
            "task",
            "id=Task-53",
            "story=Story-2",
            "kind=story",
            "increment=Inc-1",
            "state=waiting",
            "wait=Waits for the product owner to choose a layout",
        ]),
        rec(&[
            "task",
            "id=Task-61",
            "story=Story-2",
            "kind=defect",
            "increment=Inc-1",
            "state=waiting",
            "wait=Waits for Task-53",
        ]),
        rec(&[
            "answer",
            "date=2025-06-01",
            "agent=planner",
            "item=plan",
            "approves=yes",
            "question=Approve the plan?",
            "text=Approved in the existing plan.",
        ]),
    ];
    let file = app.root.join("migration.txt");
    std::fs::write(
        &file,
        lines
            .iter()
            .map(|line| format!("{line}\n"))
            .collect::<String>(),
    )
    .unwrap();
    let file_arg = file.display().to_string();
    let output = app.ok(&["import", "--file", &file_arg, R, "Migration-1"]);
    let expected_next = "Plan waiting\n\
                         Blocked task: Task-48\twaits: Waits for the font license\n\
                         Blocked task: Task-53\twaits: Waits for the product owner to choose a layout\n\
                         Blocked task: Task-61\twaits: Waits for Task-53\n";
    assert_eq!(
        output,
        format!(
            "Imported: 2 stories, 4 tasks, 0 requirements, 1 answers, 0 questions, 0 findings\n\
             {expected_next}"
        )
    );
    // A later session reads the migrated state.
    assert_eq!(app.ok(&["next"]), expected_next);
    for (task, reason) in [
        ("Task-48", "Waits for the font license"),
        ("Task-53", "Waits for the product owner to choose a layout"),
        ("Task-61", "Waits for Task-53"),
    ] {
        let shown = app.ok(&["task", "show", "--id", task]);
        assert!(shown.contains("State: waiting\n"), "{shown}");
        assert!(
            shown.contains(&format!("Wait reason: {reason}\n")),
            "{shown}"
        );
    }
    assert!(
        app.ok(&["task", "show", "--id", "Task-47"])
            .contains("State: done\n")
    );
    // A restart of the migration with the same request ID changes nothing.
    let state = app.state_text();
    assert_eq!(
        app.ok(&["import", "--file", &file_arg, R, "Migration-1"]),
        output
    );
    assert_eq!(app.state_text(), state);
}

#[test]
fn scenario_o_change_request_during_acceptance_pass() {
    // Re-plan keeps the story ready for acceptance for a new pass.
    let app = App::new("scenario_o_keep");
    approved_plan(&app);
    finish(&app, "Task-1");
    let output = answer(&app, "Story-1", "Apply; no new task.");
    assert_eq!(output, "Story acceptance: Story-1\n");
    // Re-plan adds a task.
    let app = App::new("scenario_o_add");
    approved_plan(&app);
    finish(&app, "Task-1");
    answer(&app, "Story-1", "Apply; add a task.");
    let output = task_add(&app, "Task-2", "Story-1", "rework", &["Req-1"]);
    assert_eq!(output, "Hand off to developer: Task-2\n");
    assert_eq!(story_state(&app, "Story-1"), "in-progress");
}

#[test]
fn scenario_p_loop_limit_on_a_task() {
    // Re-plan the task.
    let app = App::new("scenario_p_replan");
    approved_plan(&app);
    state(&app, "Task-1", "in-progress");
    answer(&app, "Task-1", "Re-plan the task.");
    app.change(&[
        "task",
        "update",
        "--id",
        "Task-1",
        "--done-when",
        "Criterion-2",
    ]);
    assert_eq!(
        state(&app, "Task-1", "planned"),
        "Hand off to developer: Task-1\n"
    );
    // Accept the findings: the task goes on to done with its findings cleared.
    let app = App::new("scenario_p_accept");
    approved_plan(&app);
    state(&app, "Task-1", "in-progress");
    app.change(&[
        "task",
        "state",
        "--id",
        "Task-1",
        "--to",
        "verified",
        "--finding",
        "Finding one",
    ]);
    answer(&app, "Task-1", "Accept the findings.");
    let output = app.change(&[
        "task",
        "state",
        "--id",
        "Task-1",
        "--to",
        "done",
        "--clear-findings",
    ]);
    assert_eq!(output, "Story acceptance: Story-1\n");
    // Stop: the answer is recorded and the task waits.
    let app = App::new("scenario_p_stop");
    approved_plan(&app);
    state(&app, "Task-1", "in-progress");
    answer(&app, "Task-1", "Stop.");
    let output = app.change(&[
        "task",
        "state",
        "--id",
        "Task-1",
        "--to",
        "waiting",
        "--reason",
        "Stopped at the loop limit",
    ]);
    assert_eq!(
        output,
        "Plan waiting\nBlocked task: Task-1\twaits: Stopped at the loop limit\n"
    );
}

#[test]
fn scenario_q_planner_refuses_a_state_update() {
    let app = App::new("scenario_q");
    approved_plan(&app);
    let outcome = app.refused(
        &[
            "task", "state", "--id", "Task-1", "--to", "done", R, "Probe-1",
        ],
        409,
    );
    assert!(outcome.stderr.contains("Task-1"), "{}", outcome.stderr);
    assert_eq!(task_state(&app, "Task-1"), "planned");
}

#[test]
fn scenario_r_security_finding_outside_the_task_scope() {
    let app = App::new("scenario_r");
    approved_plan(&app);
    state(&app, "Task-1", "in-progress");
    state(&app, "Task-1", "verified");
    let location = "src/auth.rs:17";
    let text = "Session token written to the log";
    let find = ["finding", "find", "--location", location, "--text", text];
    // The tester reports a finding outside the task scope,
    // and the orchestrator checks that it is new.
    assert_eq!(app.ok(&find), "Finding: none\n");
    // The product owner decides at the `Security finding` stop: record it for later.
    answer(&app, "Task-1", "Record the finding for later.");
    let output = app.change(&[
        "finding",
        "record",
        "--agent",
        "tester",
        "--item",
        "Task-1",
        "--location",
        location,
        "--text",
        text,
    ]);
    assert!(
        output.starts_with("Finding: Finding-1\tstatus: open\trecorded: new\t"),
        "{output}"
    );
    // The task continues where it stopped.
    assert!(output.ends_with("Hand off to tester: Task-1\n"), "{output}");
    assert_eq!(task_state(&app, "Task-1"), "verified");
    // The next round reports the same finding; it is known, so the task does not loop.
    assert!(
        app.ok(&find)
            .starts_with("Finding: Finding-1\tstatus: open\t")
    );
    let output = app.change(&[
        "finding",
        "record",
        "--agent",
        "reviewer",
        "--item",
        "Task-1",
        "--location",
        location,
        "--text",
        text,
    ]);
    assert!(output.contains("recorded: already recorded"), "{output}");
    assert_eq!(state(&app, "Task-1", "done"), "Story acceptance: Story-1\n");
    assert_eq!(app.plan().findings().len(), 1);
}

#[test]
fn scenario_s_every_remaining_task_waits() {
    let app = App::new("scenario_s");
    approved_plan(&app);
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
        "--depends",
        "Task-1",
    ]);
    let output = app.change(&[
        "task",
        "state",
        "--id",
        "Task-1",
        "--to",
        "waiting",
        "--reason",
        "Waits for the vendor",
    ]);
    let expected = "Plan waiting\nBlocked task: Task-1\twaits: Waits for the vendor\n\
                    Blocked task: Task-2\tdepends on: Task-1 waiting\n";
    assert_eq!(output, expected);
    assert_eq!(app.ok(&["next"]), expected);
    assert_eq!(app.ok(&["question", "list"]), "Questions: none\n");
}

#[test]
fn scenario_t_planner_restarted_repeats_requests() {
    let app = App::new("scenario_t");
    approved_plan(&app);
    let add = [
        "task",
        "add",
        "--id",
        "Task-2",
        "--story",
        "Story-1",
        "--kind",
        "defect",
        "--increment",
        "Inc-1",
        "--done-when",
        "Criterion-1",
        R,
        "Replan-1",
    ];
    let first = app.ok(&add);
    assert_eq!(app.ok(&add), first);
    assert_eq!(app.plan().tasks().len(), 2);
    finish(&app, "Task-1");
    finish(&app, "Task-2");
    let record = [
        "acceptance",
        "record",
        "--story",
        "Story-1",
        "--result",
        "failed",
        R,
        "Record-1",
    ];
    let first = app.ok(&record);
    assert_eq!(app.ok(&record), first);
    assert!(
        app.ok(&["story", "show", "--id", "Story-1"])
            .contains("Failed acceptance passes: 1\n")
    );
}

#[test]
fn scenario_w_product_owner_rejects_a_defect_task() {
    let app = App::new("scenario_w");
    approved_plan(&app);
    finish(&app, "Task-1");
    acceptance(&app, "Story-1", "passed");
    task_add(&app, "Task-2", "Story-1", "defect", &[]);
    answer(&app, "Task-2", "Reject the defect task.");
    let output = state(&app, "Task-2", "retired");
    // The added task set the acceptance to pending, so the story needs a new pass.
    assert_eq!(output, "Story acceptance: Story-1\n");
    assert_eq!(task_state(&app, "Task-2"), "retired");
}

#[test]
fn scenario_x_session_starts_on_unapproved_plan() {
    let app = App::new("scenario_x");
    req(&app, "Req-1", "draft");
    req(&app, "Req-1", "approved");
    app.change(&["story", "add", "--id", "Story-1", "--increment", "Inc-1"]);
    task_add(&app, "Task-1", "Story-1", "story", &["Req-1"]);
    assert!(
        app.ok(&["next"])
            .starts_with("Ask product owner: plan approval\n")
    );
    app.refused(
        &[
            "task",
            "state",
            "--id",
            "Task-1",
            "--to",
            "in-progress",
            R,
            "Probe-1",
        ],
        409,
    );
    let output = app.change(&[
        "answer",
        "record",
        "--item",
        "plan",
        "--agent",
        "orchestrator",
        "--question",
        "Approve the plan?",
        "--answer",
        "Approved.",
        "--approves-plan",
    ]);
    assert_eq!(output, "Hand off to developer: Task-1\n");
    state(&app, "Task-1", "in-progress");
}

#[test]
fn scenario_y1_voice_entries_added_changed_and_removed() {
    let app = App::new("scenario_y1");
    approved_plan(&app);
    app.change(&["story", "add", "--id", "Story-2", "--increment", "Inc-1"]);
    task_add(&app, "Task-2", "Story-2", "story", &["Req-1"]);
    // Changed entry: Story-1 changes through a new requirement, review, and approval,
    // and a rework task on Story-1 covers it.
    req(&app, "Req-2", "draft");
    req(&app, "Req-2", "approved");
    task_add(&app, "Task-4", "Story-1", "rework", &["Req-2"]);
    assert_eq!(story_state(&app, "Story-1"), "planned");
    // New entry: a new story.
    app.change(&["story", "add", "--id", "Story-3", "--increment", "Inc-1"]);
    task_add(&app, "Task-3", "Story-3", "story", &["Req-2"]);
    // Removed entry: the story retires after the product owner confirms.
    app.change(&["story", "retire", "--id", "Story-2"]);
    assert_eq!(story_state(&app, "Story-2"), "retired");
    assert_eq!(task_state(&app, "Task-2"), "retired");
    assert_eq!(app.ok(&["next"]), "Hand off to developer: Task-1\n");
    let report = app.ok(&["report"]);
    assert!(
        report.contains("- Req-2: not implemented, not verified"),
        "{report}"
    );
}

#[test]
fn scenario_z1_tighten_committed_verified_requirement() {
    let app = App::new("scenario_z1");
    approved_plan(&app);
    finish(&app, "Task-1");
    acceptance(&app, "Story-1", "passed");
    // New ID as draft, review, approval gate, new approved and old superseded.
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
    // Re-plan: rework for the done task that cites the old ID, acceptance pending.
    let output = app.change(&["story", "reopen", "--id", "Story-1", "--recheck", "Req-2"]);
    assert_eq!(output, "Story acceptance: Story-1\nRe-check: Req-2\n");
    let output = task_add(&app, "Task-2", "Story-1", "rework", &["Req-2"]);
    assert_eq!(output, "Hand off to developer: Task-2\n");
    assert_eq!(
        finish(&app, "Task-2"),
        "Story acceptance: Story-1\nRe-check: Req-2\n"
    );
    assert_eq!(
        acceptance(&app, "Story-1", "passed"),
        "Story done: Story-1\nIncrement done: Inc-1\nPlan complete\n"
    );
    let report = app.ok(&["report"]);
    assert!(
        report.contains("- Req-2: implemented, verified"),
        "{report}"
    );
    assert!(!report.contains("- Req-1:"), "{report}");
}

#[test]
fn scenario_z4_substantive_change_to_uncommitted_requirement() {
    let app = App::new("scenario_z4");
    approved_plan(&app);
    req(&app, "Req-1", "draft");
    assert!(!app.ok(&["report"]).contains("- Req-1:"));
    // A draft requirement cannot get new tasks until it is approved again.
    app.refused(
        &[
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
            R,
            "Probe-1",
        ],
        409,
    );
    req(&app, "Req-1", "approved");
    task_add(&app, "Task-2", "Story-1", "rework", &["Req-1"]);
    assert!(
        app.ok(&["report"])
            .contains("- Req-1: not implemented, not verified")
    );
}

#[test]
fn scenario_z5_product_owner_rejects_change_at_approval_gate() {
    let app = App::new("scenario_z5");
    approved_plan(&app);
    // A rejected change goes from draft back to approved.
    req(&app, "Req-1", "draft");
    answer(&app, "Req-1", "Reject the change.");
    req(&app, "Req-1", "approved");
    assert_eq!(app.ok(&["next"]), "Hand off to developer: Task-1\n");
    // A discarded new draft is never planned.
    req(&app, "Req-2", "draft");
    app.refused(
        &[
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
            "Req-2",
            R,
            "Probe-1",
        ],
        409,
    );
    assert_eq!(app.plan().tasks().len(), 1);
}

#[test]
fn scenario_z8_retired_story_loses_last_trace_of_requirement() {
    let app = App::new("scenario_z8");
    approved_plan(&app);
    req(&app, "Req-2", "draft");
    req(&app, "Req-2", "approved");
    app.change(&["story", "add", "--id", "Story-2", "--increment", "Inc-1"]);
    task_add(&app, "Task-2", "Story-2", "story", &["Req-1", "Req-2"]);
    task_add(&app, "Task-3", "Story-2", "story", &["Req-1"]);
    app.change(&["story", "retire", "--id", "Story-1"]);
    req(&app, "Req-1", "retired");
    // Task-3 covered only the retired requirement; Task-2 also covers Req-2.
    state(&app, "Task-3", "retired");
    assert_eq!(task_state(&app, "Task-2"), "planned");
    let report = app.ok(&["report"]);
    assert!(!report.contains("- Req-1:"), "{report}");
    assert!(report.contains("- Req-2: not implemented"), "{report}");
    assert_eq!(app.ok(&["next"]), "Hand off to developer: Task-2\n");
}

#[test]
fn scenario_z9_planner_receives_draft_requirement() {
    let app = App::new("scenario_z9");
    approved_plan(&app);
    req(&app, "Req-2", "draft");
    let outcome = app.refused(
        &[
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
            "Req-2",
            R,
            "Probe-1",
        ],
        409,
    );
    assert!(outcome.stderr.contains("Req-2"), "{}", outcome.stderr);
    req(&app, "Req-2", "approved");
    task_add(&app, "Task-2", "Story-1", "story", &["Req-2"]);
}

#[test]
fn scenario_z10_tester_finds_requirement_problem_while_task_verified() {
    let app = App::new("scenario_z10");
    approved_plan(&app);
    state(&app, "Task-1", "in-progress");
    state(&app, "Task-1", "verified");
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
    assert_eq!(task_state(&app, "Task-1"), "verified");
    assert_eq!(
        state(&app, "Task-1", "planned"),
        "Hand off to developer: Task-1\n"
    );
    let shown = app.ok(&["task", "show", "--id", "Task-1"]);
    assert!(
        shown.contains("Done when: Criterion-2\nCovers: Req-2\n"),
        "{shown}"
    );
}

#[test]
fn scenario_z11_problem_in_clause_that_a_done_task_covers() {
    let app = App::new("scenario_z11");
    approved_plan(&app);
    finish(&app, "Task-1");
    task_add(&app, "Task-2", "Story-1", "story", &["Req-1"]);
    state(&app, "Task-2", "in-progress");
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
    task_add(&app, "Task-3", "Story-1", "rework", &["Req-2"]);
    // The rework task goes before the current task, which stays in progress.
    let output = app.change(&[
        "task",
        "update",
        "--id",
        "Task-2",
        "--depends",
        "Task-3",
        "--covers",
        "Req-2",
    ]);
    assert_eq!(output, "Hand off to developer: Task-3\n");
    assert_eq!(task_state(&app, "Task-2"), "in-progress");
    state(&app, "Task-3", "in-progress");
    // Two tasks are in progress at once; the next work names the rework task.
    assert_eq!(app.ok(&["next"]), "Hand off to developer: Task-3\n");
    state(&app, "Task-3", "verified");
    state(&app, "Task-3", "done");
    assert_eq!(app.ok(&["next"]), "Hand off to developer: Task-2\n");
}

#[test]
fn scenario_z12_ambiguous_requirement_fixed_editorially() {
    let app = App::new("scenario_z12");
    approved_plan(&app);
    state(&app, "Task-1", "in-progress");
    let before = app.ok(&["task", "show", "--id", "Task-1"]);
    let output = answer(
        &app,
        "Task-1",
        "No requirement change: the clause means the clarified text.",
    );
    assert_eq!(output, "Hand off to developer: Task-1\n");
    assert_eq!(app.ok(&["task", "show", "--id", "Task-1"]), before);
}
