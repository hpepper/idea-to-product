//! Covering tasks in the requirement coverage of the status report.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`: WFST-AR-00139, WFST-AR-00157, and
//! WFST-AR-00158, for WFST-STORY-00003-Criterion-6 in `devtools/docs/USER_STORIES.md`.
//! Design: DD-016 in `devtools/docs/DESIGN.md`.
//! Each test name starts with the requirement ID it verifies.
//! WFST-AR-00139 names every task that covers the requirement, not only the counted tasks,
//! so retired tasks and tasks of retired stories are listed too.
//! All data is synthetic.

mod cli_support;

use std::fmt::Debug;
use std::fs;
use std::str::FromStr;

use cli_support::{App, approved_plan};
use devtools::model::{Answer, RequirementStatus, TaskKind, TaskState};
use devtools::plan::{NewStory, NewTask, Plan};
use devtools::report;

use TaskState::{Done, InProgress, Retired, Verified, Waiting};

fn id<T: FromStr>(value: &str) -> T
where
    T::Err: Debug,
{
    value.parse().unwrap()
}

/// Plan with approved requirements Req-1 to Req-3, Story-1 in Inc-2, Story-2 in Inc-1,
/// and Story-3 in Inc-2, so the plan order of the increments is Inc-2 before Inc-1.
/// The plan is approved.
fn plan() -> Plan {
    let mut plan = Plan::default();
    for requirement in ["Req-1", "Req-2", "Req-3"] {
        plan.set_requirement_status(id(requirement), RequirementStatus::Draft, None)
            .unwrap();
        plan.set_requirement_status(id(requirement), RequirementStatus::Approved, None)
            .unwrap();
    }
    for (story, increment) in [
        ("Story-1", "Inc-2"),
        ("Story-2", "Inc-1"),
        ("Story-3", "Inc-2"),
    ] {
        plan.add_story(NewStory {
            id: id(story),
            increment: id(increment),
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

fn add_task(plan: &mut Plan, task: &str, story: &str, increment: &str, covers: &[&str]) {
    plan.add_task(NewTask {
        id: id(task),
        story: id(story),
        kind: TaskKind::Story,
        increment: id(increment),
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

/// The item lines of one report section, without blank lines.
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

fn coverage_lines(plan: &Plan) -> Vec<String> {
    section(&report::write(plan), "Requirement Coverage")
}

#[test]
fn wfst_ar_00139_each_covering_task_is_listed_with_its_state() {
    let mut plan = plan();
    add_task(&mut plan, "Task-1", "Story-1", "Inc-2", &["Req-1", "Req-2"]);
    add_task(&mut plan, "Task-2", "Story-1", "Inc-2", &["Req-1"]);
    add_task(&mut plan, "Task-3", "Story-3", "Inc-2", &["Req-2"]);
    change(&mut plan, "Task-1", &[InProgress, Verified, Done]);
    change(&mut plan, "Task-2", &[InProgress]);
    change(&mut plan, "Task-3", &[Waiting]);
    assert_eq!(
        coverage_lines(&plan),
        [
            "- Req-1: not implemented, not verified, covering tasks Task-1 done, Task-2 in-progress",
            "- Req-2: not implemented, not verified, covering tasks Task-1 done, Task-3 waiting",
            "- Req-3: not implemented, not verified, covering tasks none",
        ]
    );
}

#[test]
fn wfst_ar_00139_task_state_follows_each_change() {
    let mut plan = plan();
    add_task(&mut plan, "Task-1", "Story-1", "Inc-2", &["Req-1"]);
    let line = |plan: &Plan| coverage_lines(plan)[0].clone();
    assert_eq!(
        line(&plan),
        "- Req-1: not implemented, not verified, covering tasks Task-1 planned"
    );
    for (step, name) in [
        (InProgress, "in-progress"),
        (Verified, "verified"),
        (Done, "done"),
    ] {
        change(&mut plan, "Task-1", &[step]);
        assert!(
            line(&plan).ends_with(&format!("covering tasks Task-1 {name}")),
            "{}",
            line(&plan)
        );
    }
}

#[test]
fn wfst_ar_00139_retired_tasks_and_tasks_of_retired_stories_are_listed() {
    let mut plan = plan();
    add_task(&mut plan, "Task-1", "Story-1", "Inc-2", &["Req-1"]);
    add_task(&mut plan, "Task-2", "Story-1", "Inc-2", &["Req-1"]);
    add_task(&mut plan, "Task-3", "Story-3", "Inc-2", &["Req-1"]);
    add_task(&mut plan, "Task-4", "Story-3", "Inc-2", &["Req-1"]);
    change(&mut plan, "Task-1", &[InProgress, Verified, Done]);
    change(&mut plan, "Task-2", &[Retired]);
    change(&mut plan, "Task-3", &[InProgress, Verified, Done]);
    // Retiring Story-3 retires its unfinished Task-4 and leaves the done Task-3 done.
    plan.retire_story(&id("Story-3")).unwrap();
    let lines = coverage_lines(&plan);
    assert_eq!(
        lines[0],
        "- Req-1: implemented, not verified, covering tasks Task-1 done, Task-2 retired, Task-3 done, Task-4 retired"
    );
}

/// The task IDs of the Tasks part of the report, which lists the tasks in plan order.
fn task_ids_in_plan_order(plan: &Plan) -> Vec<String> {
    section(&report::write(plan), "Tasks")
        .iter()
        .map(|line| line[2..].split(':').next().unwrap().to_owned())
        .collect()
}

/// The task IDs of the covering task list of one coverage line.
fn covering_ids(line: &str) -> Vec<String> {
    let (_, list) = line
        .split_once(", covering tasks ")
        .unwrap_or_else(|| panic!("no covering tasks in {line}"));
    list.split(", ")
        .map(|entry| entry.split(' ').next().unwrap().to_owned())
        .collect()
}

#[test]
fn wfst_ar_00157_each_coverage_with_its_covering_tasks_is_one_line() {
    let mut plan = plan();
    for n in 1..=30 {
        let covers: &[&str] = if n % 3 == 0 {
            &["Req-1", "Req-2"]
        } else {
            &["Req-1"]
        };
        add_task(&mut plan, &format!("Task-{n}"), "Story-1", "Inc-2", covers);
    }
    // A coverage entry continued on a further line would add an item line here.
    let entries = coverage_lines(&plan);
    assert_eq!(
        entries.len(),
        3,
        "one line per approved requirement: {entries:?}"
    );
    for (entry, requirement, tasks) in [
        (&entries[0], "Req-1", 30),
        (&entries[1], "Req-2", 10),
        (&entries[2], "Req-3", 1),
    ] {
        assert!(entry.starts_with(&format!("- {requirement}: ")), "{entry}");
        assert_eq!(covering_ids(entry).len(), tasks, "{entry}");
    }
    assert_eq!(covering_ids(&entries[2]), ["none"]);
}

/// A line-based tool that selects the line of one requirement gets its whole coverage.
#[test]
fn wfst_ar_00157_selecting_the_line_of_a_requirement_gives_all_its_covering_tasks() {
    let mut plan = plan();
    add_task(&mut plan, "Task-1", "Story-1", "Inc-2", &["Req-2"]);
    add_task(&mut plan, "Task-2", "Story-3", "Inc-2", &["Req-2"]);
    add_task(&mut plan, "Task-3", "Story-2", "Inc-1", &["Req-1", "Req-2"]);
    change(&mut plan, "Task-1", &[InProgress, Verified, Done]);
    change(&mut plan, "Task-3", &[Waiting]);
    let report = report::write(&plan);
    let selected: Vec<&str> = report
        .lines()
        .filter(|line| line.starts_with("- Req-2:"))
        .collect();
    assert_eq!(
        selected,
        [
            "- Req-2: not implemented, not verified, covering tasks Task-1 done, Task-2 planned, Task-3 waiting"
        ]
    );
}

#[test]
fn wfst_ar_00157_status_report_file_holds_one_line_per_coverage() {
    let app = App::new("wfst_ar_00157_status_report_file_holds_one_line_per_coverage");
    approved_plan(&app);
    for task in ["Task-2", "Task-3"] {
        app.change(&[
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
        ]);
    }
    let report = fs::read_to_string(app.report()).unwrap();
    assert_eq!(
        section(&report, "Requirement Coverage"),
        [
            "- Req-1: not implemented, not verified, covering tasks Task-1 planned, Task-2 planned, Task-3 planned"
        ]
    );
}

#[test]
fn wfst_ar_00158_covering_tasks_in_plan_order_not_id_or_insertion_order() {
    let mut plan = plan();
    add_task(&mut plan, "Task-1", "Story-2", "Inc-1", &["Req-1"]);
    add_task(&mut plan, "Task-3", "Story-1", "Inc-2", &["Req-1"]);
    add_task(&mut plan, "Task-2", "Story-3", "Inc-2", &["Req-1"]);
    assert!(
        coverage_lines(&plan)[0]
            .ends_with("covering tasks Task-3 planned, Task-2 planned, Task-1 planned"),
        "{:?}",
        coverage_lines(&plan)
    );
}

/// The covering tasks of each requirement keep the order of the Tasks part of the report.
#[test]
fn wfst_ar_00158_covering_tasks_follow_the_order_of_the_tasks_part() {
    let mut plan = plan();
    add_task(&mut plan, "Task-5", "Story-2", "Inc-1", &["Req-1", "Req-2"]);
    add_task(&mut plan, "Task-1", "Story-3", "Inc-2", &["Req-1"]);
    add_task(&mut plan, "Task-4", "Story-1", "Inc-2", &["Req-1", "Req-2"]);
    add_task(&mut plan, "Task-2", "Story-2", "Inc-1", &["Req-2"]);
    add_task(&mut plan, "Task-3", "Story-1", "Inc-2", &["Req-1"]);
    let order = task_ids_in_plan_order(&plan);
    assert_eq!(order, ["Task-1", "Task-4", "Task-3", "Task-5", "Task-2"]);
    let lines = coverage_lines(&plan);
    for (line, requirement) in [(&lines[0], "Req-1"), (&lines[1], "Req-2")] {
        let expected: Vec<String> = order
            .iter()
            .filter(|task| {
                plan.task(&id(task))
                    .unwrap()
                    .covers
                    .contains(&id(requirement))
            })
            .cloned()
            .collect();
        assert_eq!(covering_ids(line), expected, "{line}");
    }
    assert_eq!(
        covering_ids(&lines[0]),
        ["Task-1", "Task-4", "Task-3", "Task-5"]
    );
    assert_eq!(covering_ids(&lines[1]), ["Task-4", "Task-5", "Task-2"]);
}
