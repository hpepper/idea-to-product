//! Task update, through the library and the command line.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`:
//! WFST-FR-00143 to WFST-FR-00151, and WFST-AR-00093.
//! Each test name starts with the requirement ID it verifies.
//! Tests marked `ignore` prove an open defect; run them with `cargo test -- --ignored`.
//! All data is synthetic.

mod cli_support;

use std::fmt::Debug;
use std::str::FromStr;

use cli_support::App;
use devtools::model::{RequirementStatus, TaskKind, TaskState};
use devtools::plan::{NewStory, NewTask, Plan, TaskUpdate};
use devtools::refusal::Refusal;

fn id<T: FromStr>(value: &str) -> T
where
    T::Err: Debug,
{
    value.parse().unwrap()
}

fn ids<T: FromStr>(values: &[&str]) -> Vec<T>
where
    T::Err: Debug,
{
    values.iter().map(|value| id(value)).collect()
}

fn add_task(plan: &mut Plan, task: &str, depends_on: &[&str]) {
    plan.add_task(NewTask {
        id: id(task),
        story: id("Story-1"),
        kind: TaskKind::Story,
        increment: id("Inc-1"),
        depends_on: ids(depends_on),
        definition_of_done: ids(&["Criterion-1"]),
        covers: ids(&["Req-1"]),
    })
    .unwrap();
}

/// Req-1 and Req-2 approved, Req-3 draft, Story-1 with Task-1, Task-2, and Task-3,
/// where Task-2 depends on Task-1; the plan is approved.
fn plan() -> Plan {
    let mut plan = Plan::default();
    for requirement in ["Req-1", "Req-2", "Req-3"] {
        plan.set_requirement_status(id(requirement), RequirementStatus::Draft, None)
            .unwrap();
    }
    for requirement in ["Req-1", "Req-2"] {
        plan.set_requirement_status(id(requirement), RequirementStatus::Approved, None)
            .unwrap();
    }
    plan.add_story(NewStory {
        id: id("Story-1"),
        increment: id("Inc-1"),
        depends_on: Vec::new(),
    })
    .unwrap();
    add_task(&mut plan, "Task-1", &[]);
    add_task(&mut plan, "Task-2", &["Task-1"]);
    add_task(&mut plan, "Task-3", &[]);
    plan.record_answer(devtools::model::Answer {
        date: id("2026-11-30"),
        agent: id("orchestrator"),
        question: id("Approve the plan?"),
        answer: id("Yes."),
        item_key: id("plan"),
        question_id: None,
        approves_plan: true,
    })
    .unwrap();
    plan
}

fn update(
    depends_on: Option<&[&str]>,
    definition_of_done: Option<&[&str]>,
    covers: Option<&[&str]>,
) -> TaskUpdate {
    TaskUpdate {
        depends_on: depends_on.map(ids),
        definition_of_done: definition_of_done.map(ids),
        covers: covers.map(ids),
    }
}

/// Tells whether a refusal is the expected kind.
type RefusalCheck = fn(&Refusal) -> bool;

fn refused(plan: &mut Plan, task: &str, change: TaskUpdate) -> Refusal {
    let before = plan.clone();
    let refusal = plan.update_task(&id(task), change).unwrap_err();
    assert_eq!(*plan, before, "a refused update changed the plan");
    refusal
}

// Library.

#[test]
fn wfst_fr_00143_given_lists_replace_stored_lists() {
    let mut plan = plan();
    plan.update_task(
        &id("Task-2"),
        update(
            Some(&["Task-3"]),
            Some(&["Criterion-2", "Criterion-3"]),
            Some(&["Req-2"]),
        ),
    )
    .unwrap();
    let task = plan.task(&id("Task-2")).unwrap();
    assert_eq!(task.depends_on, ids::<devtools::id::TaskId>(&["Task-3"]));
    assert_eq!(
        task.definition_of_done,
        ids::<devtools::id::CriterionId>(&["Criterion-2", "Criterion-3"])
    );
    assert_eq!(task.covers, ids::<devtools::id::RequirementId>(&["Req-2"]));
}

#[test]
fn wfst_fr_00144_lists_not_given_stay() {
    let mut plan = plan();
    plan.update_task(&id("Task-2"), update(None, Some(&["Criterion-9"]), None))
        .unwrap();
    let task = plan.task(&id("Task-2")).unwrap();
    assert_eq!(task.depends_on, ids::<devtools::id::TaskId>(&["Task-1"]));
    assert_eq!(task.covers, ids::<devtools::id::RequirementId>(&["Req-1"]));
}

#[test]
fn wfst_fr_00145_empty_lists_clear() {
    let mut plan = plan();
    plan.update_task(&id("Task-2"), update(Some(&[]), Some(&[]), Some(&[])))
        .unwrap();
    let task = plan.task(&id("Task-2")).unwrap();
    assert!(task.depends_on.is_empty());
    assert!(task.definition_of_done.is_empty());
    assert!(task.covers.is_empty());
}

#[test]
fn wfst_fr_00148_done_or_retired_task_is_not_updatable() {
    let mut plan = plan();
    for to in [TaskState::InProgress, TaskState::Verified, TaskState::Done] {
        plan.change_task_state(&id("Task-1"), to, None).unwrap();
    }
    plan.change_task_state(&id("Task-3"), TaskState::Retired, None)
        .unwrap();
    for task in ["Task-1", "Task-3"] {
        let refusal = refused(&mut plan, task, update(None, Some(&["Criterion-2"]), None));
        assert!(
            matches!(refusal, Refusal::TaskNotUpdatable { .. }),
            "{refusal:?}"
        );
    }
}

#[test]
fn wfst_fr_00148_unknown_task_is_refused() {
    let mut plan = plan();
    let refusal = refused(
        &mut plan,
        "Task-9",
        update(None, Some(&["Criterion-2"]), None),
    );
    assert!(matches!(refusal, Refusal::UnknownTask(_)), "{refusal:?}");
}

#[test]
fn wfst_fr_00149_new_task_rules_apply_to_updated_lists() {
    let mut plan = plan();
    plan.change_task_state(&id("Task-3"), TaskState::Retired, None)
        .unwrap();
    let cases: [(TaskUpdate, RefusalCheck); 7] = [
        // WFST-FR-00017: a dependency that is not a task.
        (update(Some(&["Task-9"]), None, None), |r| {
            matches!(r, Refusal::UnknownTaskDependency { .. })
        }),
        // WFST-FR-00022: a dependency on a retired task.
        (update(Some(&["Task-3"]), None, None), |r| {
            matches!(r, Refusal::RetiredDependency { .. })
        }),
        // WFST-FR-00051: a covered requirement that is not approved.
        (update(None, None, Some(&["Req-3"])), |r| {
            matches!(r, Refusal::RequirementNotApproved { .. })
        }),
        // WFST-FR-00054: a covered ID that is not a requirement.
        (update(None, None, Some(&["Req-9"])), |r| {
            matches!(r, Refusal::UnknownRequirement(_))
        }),
        // WFST-FR-00070 to WFST-FR-00072: the same ID twice in one list.
        (update(Some(&["Task-1", "Task-1"]), None, None), |r| {
            matches!(r, Refusal::DuplicateEntry { .. })
        }),
        (update(None, None, Some(&["Req-1", "Req-1"])), |r| {
            matches!(r, Refusal::DuplicateEntry { .. })
        }),
        (
            update(None, Some(&["Criterion-1", "Criterion-1"]), None),
            |r| matches!(r, Refusal::DuplicateEntry { .. }),
        ),
    ];
    for (index, (change, expected)) in cases.into_iter().enumerate() {
        let refusal = refused(&mut plan, "Task-2", change);
        assert!(expected(&refusal), "case {index}: {refusal:?}");
    }
}

#[test]
fn wfst_fr_00149_refused_update_changes_no_list() {
    let mut plan = plan();
    // Valid dependencies and done-when criteria with an invalid covered requirement.
    refused(
        &mut plan,
        "Task-2",
        update(Some(&["Task-3"]), Some(&["Criterion-9"]), Some(&["Req-3"])),
    );
}

#[test]
fn wfst_fr_00150_dependency_cycles_are_refused() {
    let mut plan = plan();
    // Task-2 depends on Task-1, so Task-1 on Task-2 closes a cycle of two.
    let refusal = refused(&mut plan, "Task-1", update(Some(&["Task-2"]), None, None));
    assert!(
        matches!(refusal, Refusal::DependencyCycle { .. }),
        "{refusal:?}"
    );
    // Task-3 on Task-2 is fine; then Task-1 on Task-3 closes a cycle of three.
    plan.update_task(&id("Task-3"), update(Some(&["Task-2"]), None, None))
        .unwrap();
    let refusal = refused(&mut plan, "Task-1", update(Some(&["Task-3"]), None, None));
    assert!(
        matches!(refusal, Refusal::DependencyCycle { .. }),
        "{refusal:?}"
    );
    // A dependency on itself.
    let refusal = refused(&mut plan, "Task-1", update(Some(&["Task-1"]), None, None));
    assert!(
        matches!(refusal, Refusal::DependencyCycle { .. }),
        "{refusal:?}"
    );
}

#[test]
fn wfst_fr_00150_dependency_on_a_task_that_reaches_no_cycle_is_allowed() {
    let mut plan = plan();
    // Task-3 depends on Task-2, which depends on Task-1: a chain, not a cycle.
    plan.update_task(
        &id("Task-3"),
        update(Some(&["Task-2", "Task-1"]), None, None),
    )
    .unwrap();
}

#[test]
fn wfst_fr_00151_update_keeps_task_state() {
    let mut plan = plan();
    plan.change_task_state(&id("Task-1"), TaskState::InProgress, None)
        .unwrap();
    plan.change_task_state(&id("Task-3"), TaskState::Waiting, Some(id("Waits for Q-1")))
        .unwrap();
    for task in ["Task-1", "Task-2", "Task-3"] {
        let before = plan.task(&id(task)).unwrap().clone();
        plan.update_task(&id(task), update(None, Some(&["Criterion-7"]), None))
            .unwrap();
        let after = plan.task(&id(task)).unwrap();
        assert_eq!(after.state, before.state, "{task}");
        assert_eq!(after.wait_reason, before.wait_reason, "{task}");
        assert_eq!(after.changed_files, before.changed_files, "{task}");
    }
}

// Command line.

const R: &str = "--request";

fn cli_fixture(app: &App) {
    cli_support::approved_plan(app);
    app.change(&["req", "status", "--id", "Req-2", "--status", "draft"]);
    app.change(&["req", "status", "--id", "Req-2", "--status", "approved"]);
    app.change(&["req", "status", "--id", "Req-3", "--status", "draft"]);
    for (task, depends) in [("Task-2", Some("Task-1")), ("Task-3", None)] {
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
        app.change(&args);
    }
}

#[test]
fn wfst_ar_00093_task_update_is_a_changing_command() {
    let app = App::new("update_offered");
    cli_fixture(&app);
    let output = app.ok(&[
        "task",
        "update",
        "--id",
        "Task-2",
        "--done-when",
        "Criterion-2",
        R,
        "Request-1",
    ]);
    assert_eq!(output, "Hand off to developer: Task-1\n");
    // A repeat replays, and a request ID is required.
    assert_eq!(
        app.ok(&[
            "task",
            "update",
            "--id",
            "Task-2",
            "--done-when",
            "Criterion-2",
            R,
            "Request-1"
        ]),
        output
    );
    app.refused(
        &[
            "task",
            "update",
            "--id",
            "Task-2",
            "--done-when",
            "Criterion-2",
        ],
        400,
    );
    app.assert_report_current();
    let help = devtools::cli::run(
        &["help".into(), "task".into(), "update".into()],
        "2026-11-30",
    );
    assert_eq!(help.exit, 0);
    for flag in ["--clear-depends", "--clear-done-when", "--clear-covers"] {
        assert!(help.stdout.contains(flag), "{}", help.stdout);
    }
}

#[test]
fn wfst_fr_00143_wfst_fr_00144_cli_replaces_given_lists_and_keeps_others() {
    let app = App::new("update_replace");
    cli_fixture(&app);
    app.change(&[
        "task",
        "update",
        "--id",
        "Task-2",
        "--depends",
        "Task-3",
        "--depends",
        "Task-1",
        "--covers",
        "Req-2",
    ]);
    let shown = app.ok(&["task", "show", "--id", "Task-2"]);
    assert!(
        shown.contains(
            "Depends on: Task-3\nDepends on: Task-1\nDone when: Criterion-1\nCovers: Req-2\n"
        ),
        "{shown}"
    );
}

#[test]
fn wfst_fr_00145_cli_clear_switches_empty_lists() {
    let app = App::new("update_clear");
    cli_fixture(&app);
    app.change(&[
        "task",
        "update",
        "--id",
        "Task-2",
        "--clear-depends",
        "--clear-done-when",
        "--clear-covers",
    ]);
    let shown = app.ok(&["task", "show", "--id", "Task-2"]);
    for key in ["Depends on", "Done when", "Covers"] {
        assert!(!shown.contains(key), "{shown}");
    }
}

#[test]
fn wfst_fr_00146_list_and_clear_of_the_same_list_is_refused() {
    let app = App::new("update_list_and_clear");
    cli_fixture(&app);
    for (list, value, clear) in [
        ("--depends", "Task-3", "--clear-depends"),
        ("--done-when", "Criterion-2", "--clear-done-when"),
        ("--covers", "Req-2", "--clear-covers"),
    ] {
        app.refused(
            &[
                "task", "update", "--id", "Task-2", list, value, clear, R, "Probe-1",
            ],
            400,
        );
        app.refused(
            &[
                "task", "update", "--id", "Task-2", clear, list, value, R, "Probe-1",
            ],
            400,
        );
    }
    // A list with the clear switch of another list is allowed.
    app.change(&[
        "task",
        "update",
        "--id",
        "Task-2",
        "--depends",
        "Task-3",
        "--clear-covers",
    ]);
}

#[test]
fn wfst_fr_00147_update_without_list_is_refused() {
    let app = App::new("update_nothing");
    cli_fixture(&app);
    let outcome = app.refused(&["task", "update", "--id", "Task-2", R, "Probe-1"], 400);
    assert!(outcome.stderr.contains("list"), "{}", outcome.stderr);
}

#[test]
fn wfst_fr_00148_cli_done_retired_or_unknown_task_is_refused() {
    let app = App::new("update_done");
    cli_fixture(&app);
    for to in ["in-progress", "verified", "done"] {
        app.change(&["task", "state", "--id", "Task-1", "--to", to]);
    }
    app.change(&["task", "state", "--id", "Task-3", "--to", "retired"]);
    for task in ["Task-1", "Task-3"] {
        app.refused(
            &[
                "task",
                "update",
                "--id",
                task,
                "--done-when",
                "Criterion-2",
                R,
                "Probe-1",
            ],
            409,
        );
    }
    app.refused(
        &[
            "task",
            "update",
            "--id",
            "Task-9",
            "--done-when",
            "Criterion-2",
            R,
            "Probe-1",
        ],
        404,
    );
}

#[test]
fn wfst_fr_00149_cli_new_task_rules_with_their_status() {
    let app = App::new("update_rules");
    cli_fixture(&app);
    app.change(&["task", "state", "--id", "Task-3", "--to", "retired"]);
    for (flags, status) in [
        (&["--depends", "Task-9"][..], 404),
        (&["--depends", "Task-3"][..], 409),
        (&["--covers", "Req-3"][..], 409),
        (&["--covers", "Req-9"][..], 404),
        (&["--depends", "Task-1", "--depends", "Task-1"][..], 400),
        (&["--covers", "Req-1", "--covers", "Req-1"][..], 400),
        (
            &["--done-when", "Criterion-1", "--done-when", "Criterion-1"][..],
            400,
        ),
        (&["--depends", "-bad"][..], 400),
    ] {
        let mut args = vec!["task", "update", "--id", "Task-2"];
        args.extend(flags);
        args.extend([R, "Probe-1"]);
        app.refused(&args, status);
    }
}

#[test]
fn wfst_fr_00150_cli_cycle_is_a_conflict() {
    let app = App::new("update_cycle");
    cli_fixture(&app);
    let outcome = app.refused(
        &[
            "task",
            "update",
            "--id",
            "Task-1",
            "--depends",
            "Task-2",
            R,
            "Probe-1",
        ],
        409,
    );
    assert!(outcome.stderr.contains("Task-2"), "{}", outcome.stderr);
}

/// Regression test for Defect-10:
/// a dependency of a task on itself is a dependency cycle,
/// so the tool answers 409, as DD-010 gives for a dependency rule, WFST-AR-00117.
#[test]
fn wfst_fr_00150_cli_dependency_on_itself_is_a_conflict() {
    let app = App::new("update_self");
    cli_fixture(&app);
    let outcome = app.refused(
        &[
            "task",
            "update",
            "--id",
            "Task-1",
            "--depends",
            "Task-1",
            R,
            "Probe-1",
        ],
        409,
    );
    assert!(!outcome.stderr.contains("not a task"), "{}", outcome.stderr);
}

#[test]
fn wfst_fr_00151_cli_update_keeps_task_state() {
    let app = App::new("update_state");
    cli_fixture(&app);
    app.change(&["task", "state", "--id", "Task-1", "--to", "in-progress"]);
    app.change(&["task", "state", "--id", "Task-1", "--to", "verified"]);
    app.change(&[
        "task",
        "update",
        "--id",
        "Task-1",
        "--done-when",
        "Criterion-2",
    ]);
    assert!(
        app.ok(&["task", "show", "--id", "Task-1"])
            .contains("State: verified\n")
    );
    assert_eq!(app.ok(&["next"]), "Hand off to tester: Task-1\n");
}

// WFST-FR-00152: task work on a task update, with the rules of a task state change.

fn update_args<'a>(task: &'a str, flags: &[&'a str]) -> Vec<&'a str> {
    let mut args = vec!["task", "update", "--id", task];
    args.extend(flags);
    args
}

fn shown_task(app: &App, task: &str) -> String {
    app.ok(&["task", "show", "--id", task])
}

#[test]
fn wfst_fr_00152_wfst_fr_00137_findings_are_given_and_replaced() {
    let app = App::new("work_findings");
    cli_fixture(&app);
    app.change(&update_args(
        "Task-1",
        &["--finding", "Finding one", "--finding", "Finding two"],
    ));
    assert!(
        shown_task(&app, "Task-1")
            .ends_with("Open review finding: Finding one\nOpen review finding: Finding two\n")
    );
    app.change(&update_args("Task-1", &["--finding", "Finding three"]));
    let shown = shown_task(&app, "Task-1");
    assert!(
        shown.ends_with("Open review finding: Finding three\n"),
        "{shown}"
    );
    assert!(!shown.contains("Finding one"), "{shown}");
    // A list update without findings keeps the open findings.
    app.change(&update_args("Task-1", &["--done-when", "Criterion-2"]));
    assert!(shown_task(&app, "Task-1").contains("Open review finding: Finding three\n"));
}

#[test]
fn wfst_fr_00152_wfst_fr_00141_clear_findings_empties_them() {
    let app = App::new("work_clear");
    cli_fixture(&app);
    app.change(&update_args("Task-1", &["--finding", "Finding one"]));
    app.change(&update_args("Task-1", &["--clear-findings"]));
    assert!(!shown_task(&app, "Task-1").contains("Open review finding"));
}

#[test]
fn wfst_fr_00152_wfst_fr_00142_findings_with_clear_findings_is_refused() {
    let app = App::new("work_findings_and_clear");
    cli_fixture(&app);
    app.change(&update_args("Task-1", &["--finding", "Finding one"]));
    for flags in [
        &["--finding", "Finding two", "--clear-findings", R, "Probe-1"][..],
        &["--clear-findings", "--finding", "Finding two", R, "Probe-1"][..],
    ] {
        app.refused(&update_args("Task-1", flags), 400);
    }
    assert!(shown_task(&app, "Task-1").contains("Open review finding: Finding one\n"));
}

#[test]
fn wfst_fr_00152_wfst_fr_00136_changed_files_are_added_and_replaced() {
    let app = App::new("work_files");
    cli_fixture(&app);
    app.change(&update_args(
        "Task-1",
        &[
            "--changed-file",
            "src/a.rs",
            "--summary",
            "Adds a",
            "--changed-file",
            "src/b.rs",
            "--summary",
            "Adds b",
        ],
    ));
    app.change(&update_args(
        "Task-1",
        &[
            "--changed-file",
            "src/b.rs",
            "--summary",
            "Fixes b",
            "--changed-file",
            "src/c.rs",
            "--summary",
            "Adds c",
        ],
    ));
    let shown = shown_task(&app, "Task-1");
    assert!(
        shown.contains(
            "Changed file: src/a.rs\tsummary: Adds a\nChanged file: src/b.rs\tsummary: Fixes b\n\
             Changed file: src/c.rs\tsummary: Adds c\n"
        ),
        "{shown}"
    );
}

#[test]
fn wfst_fr_00152_wfst_fr_00135_wfst_fr_00138_pairing_and_duplicate_paths_are_refused() {
    let app = App::new("work_pairing");
    cli_fixture(&app);
    for flags in [
        &["--changed-file", "src/a.rs", R, "Probe-1"][..],
        &["--summary", "Adds a", R, "Probe-1"][..],
        &[
            "--changed-file",
            "src/a.rs",
            "--changed-file",
            "src/b.rs",
            "--summary",
            "Adds a",
            R,
            "Probe-1",
        ][..],
        &[
            "--changed-file",
            "src/a.rs",
            "--summary",
            "Adds a",
            "--changed-file",
            "src/a.rs",
            "--summary",
            "Adds a again",
            R,
            "Probe-1",
        ][..],
        // A valid list change does not make an invalid task work acceptable.
        &[
            "--done-when",
            "Criterion-2",
            "--changed-file",
            "src/a.rs",
            R,
            "Probe-1",
        ][..],
    ] {
        app.refused(&update_args("Task-1", flags), 400);
    }
    let shown = shown_task(&app, "Task-1");
    assert!(
        !shown.contains("Changed file") && !shown.contains("Criterion-2"),
        "{shown}"
    );
}

#[test]
fn wfst_fr_00152_wfst_fr_00148_task_work_on_done_or_retired_task_is_refused() {
    let app = App::new("work_done");
    cli_fixture(&app);
    for to in ["in-progress", "verified", "done"] {
        app.change(&["task", "state", "--id", "Task-1", "--to", to]);
    }
    app.change(&["task", "state", "--id", "Task-3", "--to", "retired"]);
    for task in ["Task-1", "Task-3"] {
        for flags in [
            &["--finding", "Late finding", R, "Probe-1"][..],
            &["--clear-findings", R, "Probe-1"][..],
            &[
                "--changed-file",
                "src/late.rs",
                "--summary",
                "Late change",
                R,
                "Probe-1",
            ][..],
        ] {
            app.refused(&update_args(task, flags), 409);
        }
        let shown = shown_task(&app, task);
        assert!(!shown.contains("Late"), "{shown}");
    }
}

#[test]
fn wfst_fr_00147_update_with_only_task_work_is_accepted() {
    let app = App::new("work_only");
    cli_fixture(&app);
    app.change(&["task", "state", "--id", "Task-1", "--to", "in-progress"]);
    for flags in [
        &["--finding", "Finding one"][..],
        &["--clear-findings"][..],
        &["--changed-file", "src/a.rs", "--summary", "Adds a"][..],
    ] {
        let output = app.change(&update_args("Task-1", flags));
        assert_eq!(output, "Hand off to developer: Task-1\n");
    }
    let shown = shown_task(&app, "Task-1");
    assert!(shown.contains("State: in-progress\n"), "{shown}");
    assert!(
        !shown.contains("Depends on") && shown.contains("Done when: Criterion-1\nCovers: Req-1\n"),
        "{shown}"
    );
    app.assert_report_current();
}
