//! Requirement coverage tests through the public library API.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`: WFST-FR-00045 to WFST-FR-00047.
//! Each test name starts with the requirement ID it verifies.
//! The library offers no query for the stories that map to a requirement,
//! so WFST-FR-00045 is verified through the verified flag of WFST-FR-00047.

use std::fmt::Debug;
use std::str::FromStr;

use devtools::derive::Coverage;
use devtools::model::{AcceptanceResult, RequirementStatus, TaskKind, TaskState};
use devtools::plan::{NewStory, NewTask, Plan};

use TaskState::{Done, InProgress, Retired, Verified};

fn id<T: FromStr>(value: &str) -> T
where
    T::Err: Debug,
{
    value.parse().unwrap()
}

/// Approved plan with approved requirements Req-1 and Req-2,
/// and stories Story-1 and Story-2.
fn plan() -> Plan {
    let mut plan = Plan::default();
    for req in ["Req-1", "Req-2"] {
        plan.set_requirement_status(id(req), RequirementStatus::Draft, None)
            .unwrap();
        plan.set_requirement_status(id(req), RequirementStatus::Approved, None)
            .unwrap();
    }
    for story in ["Story-1", "Story-2"] {
        plan.add_story(NewStory {
            id: id(story),
            increment: id("MVP"),
            depends_on: Vec::new(),
        })
        .unwrap();
    }
    approve_plan(&mut plan);
    plan
}

fn add_task(plan: &mut Plan, task_id: &str, story_id: &str, covers: &[&str]) {
    plan.add_task(NewTask {
        id: id(task_id),
        story: id(story_id),
        kind: TaskKind::Story,
        increment: id("MVP"),
        depends_on: Vec::new(),
        definition_of_done: vec![id("Criterion-1")],
        covers: covers.iter().map(|req| id(req)).collect(),
    })
    .unwrap();
}

fn move_task(plan: &mut Plan, task_id: &str, to: TaskState) {
    let path: &[TaskState] = match to {
        InProgress => &[InProgress],
        Verified => &[InProgress, Verified],
        Done => &[InProgress, Verified, Done],
        Retired => &[Retired],
        _ => unreachable!("not used by these tests"),
    };
    for &step in path {
        plan.change_task_state(&id(task_id), step, None).unwrap();
    }
}

fn pass(plan: &mut Plan, story_id: &str) {
    plan.record_acceptance(&id(story_id), AcceptanceResult::Passed, Vec::new())
        .unwrap();
}

fn coverage(plan: &Plan, req: &str) -> Coverage {
    plan.coverage(&id(req)).unwrap()
}

const NOTHING: Coverage = Coverage {
    implemented: false,
    verified: false,
};
const IMPLEMENTED: Coverage = Coverage {
    implemented: true,
    verified: false,
};
const VERIFIED: Coverage = Coverage {
    implemented: true,
    verified: true,
};

#[test]
fn wfst_fr_00045_retired_task_does_not_map_its_story() {
    let mut plan = plan();
    add_task(&mut plan, "Task-1", "Story-1", &["Req-1"]);
    add_task(&mut plan, "Task-2", "Story-2", &["Req-1"]);
    move_task(&mut plan, "Task-1", Done);
    pass(&mut plan, "Story-1");
    assert_eq!(
        coverage(&plan, "Req-1"),
        NOTHING,
        "Task-2 of Story-2 still maps Story-2"
    );

    move_task(&mut plan, "Task-2", Retired);
    assert_eq!(coverage(&plan, "Req-1"), VERIFIED, "Story-2 no longer maps");
}

/// A story maps through its covering tasks only, not through other tasks of the story.
#[test]
fn wfst_fr_00045_story_maps_only_through_tasks_that_cover_the_requirement() {
    let mut plan = plan();
    add_task(&mut plan, "Task-1", "Story-1", &["Req-1"]);
    add_task(&mut plan, "Task-2", "Story-2", &["Req-2"]);
    move_task(&mut plan, "Task-1", Done);
    pass(&mut plan, "Story-1");
    assert_eq!(coverage(&plan, "Req-1"), VERIFIED);
    assert_eq!(coverage(&plan, "Req-2"), NOTHING);
}

#[test]
fn wfst_fr_00046_requirement_without_covering_task_is_not_implemented() {
    let mut plan = plan();
    assert_eq!(coverage(&plan, "Req-1"), NOTHING);
    add_task(&mut plan, "Task-1", "Story-1", &["Req-1"]);
    move_task(&mut plan, "Task-1", Retired);
    assert_eq!(
        coverage(&plan, "Req-1"),
        NOTHING,
        "only a retired task covers it"
    );
}

#[test]
fn wfst_fr_00046_implemented_when_every_covering_task_is_done() {
    let mut plan = plan();
    add_task(&mut plan, "Task-1", "Story-1", &["Req-1", "Req-2"]);
    add_task(&mut plan, "Task-2", "Story-2", &["Req-1"]);
    add_task(&mut plan, "Task-3", "Story-2", &["Req-1"]);
    for to in [InProgress, Verified] {
        plan.change_task_state(&id("Task-1"), to, None).unwrap();
        assert_eq!(coverage(&plan, "Req-1"), NOTHING, "Task-1 {to}");
    }
    plan.change_task_state(&id("Task-1"), Done, None).unwrap();
    move_task(&mut plan, "Task-2", Done);
    assert_eq!(coverage(&plan, "Req-1"), NOTHING, "Task-3 is planned");
    assert_eq!(coverage(&plan, "Req-2"), IMPLEMENTED);

    move_task(&mut plan, "Task-3", Retired);
    assert_eq!(
        coverage(&plan, "Req-1"),
        IMPLEMENTED,
        "retired Task-3 is ignored"
    );
}

#[test]
fn wfst_fr_00046_requirement_that_is_not_approved_has_no_coverage() {
    // WFST-FR-00204 allows no change between draft, superseded, and retired,
    // so each status gets its own plan with a done covering task.
    for (status, replacement) in [
        (RequirementStatus::Superseded, Some(id("Req-2"))),
        (RequirementStatus::Draft, None),
        (RequirementStatus::Retired, None),
    ] {
        let mut plan = plan();
        add_task(&mut plan, "Task-1", "Story-1", &["Req-1"]);
        move_task(&mut plan, "Task-1", Done);
        plan.set_requirement_status(id("Req-1"), status, replacement)
            .unwrap();
        assert_eq!(plan.coverage(&id("Req-1")), None, "{status}");
    }
    assert_eq!(plan().coverage(&id("Req-9")), None, "unknown");
}

#[test]
fn wfst_fr_00047_verified_when_every_mapped_story_passed() {
    let mut plan = plan();
    add_task(&mut plan, "Task-1", "Story-1", &["Req-1"]);
    add_task(&mut plan, "Task-2", "Story-2", &["Req-1"]);
    move_task(&mut plan, "Task-1", Done);
    move_task(&mut plan, "Task-2", Done);
    assert_eq!(coverage(&plan, "Req-1"), IMPLEMENTED, "no story passed");

    pass(&mut plan, "Story-1");
    assert_eq!(coverage(&plan, "Req-1"), IMPLEMENTED, "Story-2 pending");

    pass(&mut plan, "Story-2");
    assert_eq!(coverage(&plan, "Req-1"), VERIFIED);
}

#[test]
fn wfst_fr_00047_reopened_or_failed_acceptance_is_not_verified() {
    let mut plan = plan();
    add_task(&mut plan, "Task-1", "Story-1", &["Req-1"]);
    move_task(&mut plan, "Task-1", Done);
    plan.record_acceptance(&id("Story-1"), AcceptanceResult::Failed, Vec::new())
        .unwrap();
    assert_eq!(coverage(&plan, "Req-1"), IMPLEMENTED, "failed pass");

    pass(&mut plan, "Story-1");
    assert_eq!(coverage(&plan, "Req-1"), VERIFIED);
    plan.reopen_acceptance(&id("Story-1"), vec![id("Req-1")])
        .unwrap();
    assert_eq!(coverage(&plan, "Req-1"), IMPLEMENTED, "reopened");
}

/// A story without covering tasks passed acceptance, but maps to no requirement.
#[test]
fn wfst_fr_00047_no_mapped_story_is_not_verified() {
    let mut plan = plan();
    pass(&mut plan, "Story-1");
    assert_eq!(coverage(&plan, "Req-1"), NOTHING);
}

/// Work of a retired story no longer counts, so the retired story maps to nothing,
/// and the requirement rests on Story-1 alone.
#[test]
fn wfst_fr_00045_retired_story_with_done_task_no_longer_maps() {
    let mut plan = plan();
    add_task(&mut plan, "Task-1", "Story-1", &["Req-1"]);
    add_task(&mut plan, "Task-2", "Story-2", &["Req-1"]);
    move_task(&mut plan, "Task-1", Done);
    move_task(&mut plan, "Task-2", Done);
    pass(&mut plan, "Story-1");
    plan.retire_story(&id("Story-2")).unwrap();
    assert_eq!(coverage(&plan, "Req-1"), VERIFIED);
}

/// A requirement covered only by done work of a retired story is uncovered again.
#[test]
fn wfst_fr_00046_done_task_of_retired_story_does_not_implement() {
    let mut plan = plan();
    add_task(&mut plan, "Task-1", "Story-1", &["Req-1"]);
    move_task(&mut plan, "Task-1", Done);
    plan.retire_story(&id("Story-1")).unwrap();
    assert_eq!(coverage(&plan, "Req-1"), NOTHING);
}

/// Records the plan approval the way the orchestrator does:
/// as a product owner answer with the approval marker, WFST-FR-00126.
fn approve_plan(plan: &mut Plan) {
    plan.record_answer(devtools::model::Answer {
        date: id("2026-11-29"),
        agent: id("orchestrator"),
        question: id("Approve the plan?"),
        answer: id("Approved."),
        item_key: id("plan"),
        question_id: None,
        approves_plan: true,
    })
    .unwrap();
}
