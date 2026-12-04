//! Tester cases for the covering tasks in the requirement coverage of the status report.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`: WFST-AR-00139, WFST-AR-00157, and
//! WFST-AR-00158, for WFST-STORY-00003-Criterion-6 in `devtools/docs/USER_STORIES.md`.
//! The cases are derived from the requirement text, independent of the developer tests
//! in `requirement_coverage_tasks.rs`.
//! Each test name starts with the requirement ID it verifies.
//! All data is synthetic.

mod cli_support;

use std::fmt::Debug;
use std::fs;
use std::str::FromStr;

use cli_support::{App, approved_plan};
use devtools::model::{Answer, RequirementStatus, TaskKind, TaskState};
use devtools::plan::{NewStory, NewTask, Plan, TaskUpdate};
use devtools::{report, store};

use TaskState::{Done, InProgress, Retired, Verified, Waiting};

fn id<T: FromStr>(value: &str) -> T
where
    T::Err: Debug,
{
    value.parse().unwrap()
}

/// Approved plan with approved Req-1 and Req-2, and Story-1 and Story-2 in Inc-1.
fn plan() -> Plan {
    let mut plan = Plan::default();
    for requirement in ["Req-1", "Req-2"] {
        plan.set_requirement_status(id(requirement), RequirementStatus::Draft, None)
            .unwrap();
        plan.set_requirement_status(id(requirement), RequirementStatus::Approved, None)
            .unwrap();
    }
    for story in ["Story-1", "Story-2"] {
        plan.add_story(NewStory {
            id: id(story),
            increment: id("Inc-1"),
            depends_on: Vec::new(),
        })
        .unwrap();
    }
    plan.record_answer(Answer {
        date: id("2026-12-03"),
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

fn add_task(plan: &mut Plan, task: &str, story: &str, covers: &[&str]) {
    plan.add_task(NewTask {
        id: id(task),
        story: id(story),
        kind: TaskKind::Story,
        increment: id("Inc-1"),
        depends_on: Vec::new(),
        definition_of_done: vec![id("Criterion-1")],
        covers: covers.iter().map(|value| id(value)).collect(),
    })
    .unwrap();
}

fn change(plan: &mut Plan, task: &str, path: &[TaskState]) {
    for &step in path {
        let reason = (step == Waiting).then(|| id("Waits for the product owner"));
        plan.change_task_state(&id(task), step, reason).unwrap();
    }
}

fn section(report: &str, heading: &str) -> Vec<String> {
    let title = format!("## {heading}");
    let mut lines = report.lines().skip_while(|line| *line != title);
    assert_eq!(lines.next(), Some(title.as_str()), "no section {heading}");
    lines
        .take_while(|line| !line.starts_with("## "))
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect()
}

fn coverage(plan: &Plan) -> Vec<String> {
    section(&report::write(plan), "Requirement Coverage")
}

/// The covering task list of one coverage line, as written after "covering tasks ".
fn covering_list(line: &str) -> &str {
    line.split_once(", covering tasks ")
        .unwrap_or_else(|| panic!("no covering tasks in {line}"))
        .1
}

#[test]
fn wfst_ar_00139_every_task_state_is_named_on_the_coverage_line() {
    let mut plan = plan();
    for task in ["Task-1", "Task-2", "Task-3", "Task-4", "Task-5", "Task-6"] {
        add_task(&mut plan, task, "Story-1", &["Req-1"]);
    }
    change(&mut plan, "Task-2", &[InProgress]);
    change(&mut plan, "Task-3", &[InProgress, Verified]);
    change(&mut plan, "Task-4", &[Waiting]);
    change(&mut plan, "Task-5", &[InProgress, Verified, Done]);
    change(&mut plan, "Task-6", &[Retired]);
    assert_eq!(
        covering_list(&coverage(&plan)[0]),
        "Task-1 planned, Task-2 in-progress, Task-3 verified, Task-4 waiting, Task-5 done, Task-6 retired"
    );
}

/// Sixty tasks in Story-1; the even-indexed tasks also cover Req-2.
fn many_tasks_plan() -> (Plan, Vec<String>) {
    let mut plan = plan();
    let tasks: Vec<String> = (1..=60).map(|n| format!("Task-{n}")).collect();
    for (n, task) in tasks.iter().enumerate() {
        let covers: &[&str] = if n % 2 == 0 {
            &["Req-1", "Req-2"]
        } else {
            &["Req-1"]
        };
        add_task(&mut plan, task, "Story-1", covers);
    }
    (plan, tasks)
}

#[test]
fn wfst_ar_00139_each_covering_task_is_listed_exactly_once_for_many_tasks() {
    let (plan, tasks) = many_tasks_plan();
    let lines = coverage(&plan);
    let mut req_1: Vec<&str> = covering_list(&lines[0]).split(", ").collect();
    req_1.sort_unstable();
    let mut expected_1: Vec<String> = tasks.iter().map(|t| format!("{t} planned")).collect();
    expected_1.sort_unstable();
    assert_eq!(req_1, expected_1);
    let mut req_2: Vec<&str> = covering_list(&lines[1]).split(", ").collect();
    req_2.sort_unstable();
    let mut expected_2: Vec<String> = tasks
        .iter()
        .step_by(2)
        .map(|t| format!("{t} planned"))
        .collect();
    expected_2.sort_unstable();
    assert_eq!(req_2, expected_2);
}

#[test]
fn wfst_ar_00157_many_covering_tasks_stay_on_one_line_per_requirement() {
    let (plan, _) = many_tasks_plan();
    // A coverage entry continued on a further line would add an item line here.
    let lines = coverage(&plan);
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines[0].starts_with("- Req-1: "), "{}", lines[0]);
    assert!(lines[1].starts_with("- Req-2: "), "{}", lines[1]);
    assert_eq!(covering_list(&lines[0]).split(", ").count(), 60);
    assert_eq!(covering_list(&lines[1]).split(", ").count(), 30);
}

#[test]
fn wfst_ar_00158_many_covering_tasks_in_plan_order() {
    let (plan, tasks) = many_tasks_plan();
    let lines = coverage(&plan);
    let req_1: Vec<&str> = covering_list(&lines[0]).split(", ").collect();
    let expected_1: Vec<String> = tasks.iter().map(|t| format!("{t} planned")).collect();
    assert_eq!(req_1, expected_1);
    let req_2: Vec<&str> = covering_list(&lines[1]).split(", ").collect();
    let expected_2: Vec<String> = tasks
        .iter()
        .step_by(2)
        .map(|t| format!("{t} planned"))
        .collect();
    assert_eq!(req_2, expected_2);
}

#[test]
fn wfst_ar_00139_updated_covers_move_the_task_between_requirements() {
    let mut plan = plan();
    add_task(&mut plan, "Task-1", "Story-1", &["Req-1"]);
    plan.update_task(
        &id("Task-1"),
        TaskUpdate {
            covers: Some(vec![id("Req-2")]),
            ..TaskUpdate::default()
        },
    )
    .unwrap();
    let lines = coverage(&plan);
    assert_eq!(covering_list(&lines[0]), "none");
    assert_eq!(covering_list(&lines[1]), "Task-1 planned");
}

#[test]
fn wfst_ar_00139_tasks_of_a_deferred_story_are_listed_with_their_state() {
    let mut plan = plan();
    add_task(&mut plan, "Task-1", "Story-2", &["Req-1"]);
    add_task(&mut plan, "Task-2", "Story-2", &["Req-1"]);
    change(&mut plan, "Task-1", &[InProgress, Verified, Done]);
    plan.defer_story(&id("Story-2")).unwrap();
    assert_eq!(
        covering_list(&coverage(&plan)[0]),
        "Task-1 done, Task-2 retired"
    );
}

#[test]
fn wfst_ar_00139_superseded_requirement_has_no_coverage_and_lends_no_tasks() {
    let mut plan = plan();
    add_task(&mut plan, "Task-1", "Story-1", &["Req-1"]);
    add_task(&mut plan, "Task-2", "Story-1", &["Req-2"]);
    plan.set_requirement_status(
        id("Req-1"),
        RequirementStatus::Superseded,
        Some(id("Req-2")),
    )
    .unwrap();
    assert_eq!(
        coverage(&plan),
        ["- Req-2: not implemented, not verified, covering tasks Task-2 planned"]
    );
}

#[test]
fn wfst_ar_00139_listing_does_not_change_the_derived_coverage() {
    // A retired task is listed, but the requirement still counts only counted tasks.
    let mut plan = plan();
    add_task(&mut plan, "Task-1", "Story-1", &["Req-1"]);
    change(&mut plan, "Task-1", &[Retired]);
    assert_eq!(
        coverage(&plan)[0],
        "- Req-1: not implemented, not verified, covering tasks Task-1 retired"
    );
}

#[test]
fn wfst_ar_00139_coverage_survives_a_state_file_round_trip() {
    let mut plan = plan();
    add_task(&mut plan, "Task-1", "Story-1", &["Req-1", "Req-2"]);
    add_task(&mut plan, "Task-2", "Story-2", &["Req-1"]);
    change(&mut plan, "Task-1", &[InProgress, Verified]);
    change(&mut plan, "Task-2", &[Waiting]);
    let reloaded = store::read(&store::write(&plan)).unwrap();
    assert_eq!(coverage(&reloaded), coverage(&plan));
    assert_eq!(
        covering_list(&coverage(&reloaded)[0]),
        "Task-1 verified, Task-2 waiting"
    );
}

/// Security: free text of a task, its wait reason and review findings,
/// must not reach the coverage line or add a coverage line.
#[test]
fn wfst_ar_00139_free_text_cannot_inject_into_the_coverage_section() {
    let app = App::new("wfst_ar_00139_free_text_cannot_inject_into_the_coverage_section");
    approved_plan(&app);
    // A line break in free text is refused, so the report file stays as it was.
    app.refused(
        &[
            "task",
            "state",
            "--id",
            "Task-1",
            "--to",
            "waiting",
            "--reason",
            "x\n\n## Requirement Coverage\n\n- Req-9: implemented, verified, covering tasks Task-9 done",
            "--request",
            "Inject-1",
        ],
        400,
    );
    app.change(&[
        "task",
        "state",
        "--id",
        "Task-1",
        "--to",
        "waiting",
        "--reason",
        "x, covering tasks Task-9 done ## Requirement Coverage - Req-9: <b>[x](y)</b>",
    ]);
    let report = fs::read_to_string(app.report()).unwrap();
    assert_eq!(
        section(&report, "Requirement Coverage"),
        ["- Req-1: not implemented, not verified, covering tasks Task-1 waiting"]
    );
    assert_eq!(
        report
            .lines()
            .filter(|line| *line == "## Requirement Coverage")
            .count(),
        1
    );
    assert!(!report.lines().any(|line| line.starts_with("- Req-9")));
}

/// The report file, the `report` command, and a fresh rendering of the stored state agree,
/// after a `task update --covers` through the command line.
#[test]
fn wfst_ar_00139_command_line_update_and_report_command_agree() {
    let app = App::new("wfst_ar_00139_command_line_update_and_report_command_agree");
    approved_plan(&app);
    app.change(&["req", "status", "--id", "Req-2", "--status", "draft"]);
    app.change(&["req", "status", "--id", "Req-2", "--status", "approved"]);
    app.change(&[
        "task", "update", "--id", "Task-1", "--covers", "Req-1", "--covers", "Req-2",
    ]);
    app.change(&["task", "state", "--id", "Task-1", "--to", "in-progress"]);
    let file = fs::read_to_string(app.report()).unwrap();
    assert_eq!(
        section(&file, "Requirement Coverage"),
        [
            "- Req-1: not implemented, not verified, covering tasks Task-1 in-progress",
            "- Req-2: not implemented, not verified, covering tasks Task-1 in-progress",
        ]
    );
    app.assert_report_current();
    let printed = app.ok(&["report"]);
    assert_eq!(
        section(&printed, "Requirement Coverage"),
        section(&file, "Requirement Coverage")
    );
}

/// Through the command line: the plan order of WFST-FR-00114 to WFST-FR-00116
/// (increments by first naming, then tasks by when they were added) differs here
/// from ID order, from lexical ID order, and from insertion order.
fn mixed_order_app(test: &str) -> App {
    let app = App::new(test);
    approved_plan(&app);
    app.change(&["story", "add", "--id", "Story-2", "--increment", "Inc-2"]);
    for (task, story, increment) in [
        ("Task-9", "Story-2", "Inc-2"),
        ("Task-3", "Story-1", "Inc-1"),
        ("Task-10", "Story-2", "Inc-2"),
        ("Task-2", "Story-1", "Inc-1"),
    ] {
        app.change(&[
            "task",
            "add",
            "--id",
            task,
            "--story",
            story,
            "--kind",
            "story",
            "--increment",
            increment,
            "--done-when",
            "Criterion-1",
            "--covers",
            "Req-1",
        ]);
    }
    app.change(&["task", "state", "--id", "Task-10", "--to", "in-progress"]);
    app.change(&[
        "task",
        "state",
        "--id",
        "Task-3",
        "--to",
        "waiting",
        "--reason",
        "Waits for the product owner",
    ]);
    app
}

#[test]
fn wfst_ar_00158_command_line_covering_tasks_in_plan_order_across_increments() {
    let app = mixed_order_app(
        "wfst_ar_00158_command_line_covering_tasks_in_plan_order_across_increments",
    );
    let report = fs::read_to_string(app.report()).unwrap();
    assert_eq!(
        covering_list(&section(&report, "Requirement Coverage")[0]),
        "Task-1 planned, Task-3 waiting, Task-2 planned, Task-9 planned, Task-10 in-progress"
    );
}

/// A line-based tool selecting the line of Req-1 gets the whole coverage, and the report
/// holds no carriage return or other line separator that a tool could split on.
#[test]
fn wfst_ar_00157_command_line_selected_line_holds_the_whole_coverage() {
    let app = mixed_order_app("wfst_ar_00157_command_line_selected_line_holds_the_whole_coverage");
    let report = fs::read_to_string(app.report()).unwrap();
    assert!(
        !report.contains(['\r', '\u{0b}', '\u{0c}', '\u{85}', '\u{2028}', '\u{2029}']),
        "{report:?}"
    );
    let selected: Vec<&str> = report
        .lines()
        .filter(|line| line.contains("Req-1"))
        .collect();
    assert_eq!(
        selected,
        [
            "- Req-1: not implemented, not verified, covering tasks Task-1 planned, Task-3 waiting, Task-2 planned, Task-9 planned, Task-10 in-progress"
        ]
    );
}
