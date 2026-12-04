//! Plan order, the next work answer, and the gate lines through the public library API.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`:
//! WFST-FR-00095, WFST-FR-00096, WFST-FR-00100 to WFST-FR-00110,
//! WFST-FR-00114 to WFST-FR-00117, WFST-FR-00191, and WFST-FR-00192.
//! Each test name starts with the requirement ID it verifies.
//! There is no command layer yet,
//! so a gate line test clones the plan before an operation and compares the two plans.
//! All data is synthetic.

use std::fmt::Debug;
use std::str::FromStr;

use devtools::id::{PLAN_KEY, Text};
use devtools::model::{AcceptanceResult, Answer, StoryState, TaskKind, TaskState};
use devtools::next::{
    BlockedStory, BlockedTask, Blocker, FAILED_ACCEPTANCE_DEFAULT, FAILED_ACCEPTANCE_OPTIONS,
    FAILED_PASS_LIMIT, GateLine, NextWork, PLAN_APPROVAL_DEFAULT, PLAN_APPROVAL_OPTIONS,
    PLAN_APPROVAL_QUESTION, gate_lines,
};
use devtools::plan::{NewQuestion, NewStory, NewTask, Plan};
use devtools::refusal::Refusal;

use TaskState::{Done, InProgress, Planned, Retired, Verified, Waiting};

fn id<T: FromStr>(value: &str) -> T
where
    T::Err: Debug,
{
    value.parse().unwrap()
}

fn add_story_with(plan: &mut Plan, story_id: &str, increment: &str, depends_on: &[&str]) {
    plan.add_story(NewStory {
        id: id(story_id),
        increment: id(increment),
        depends_on: depends_on.iter().map(|dep| id(dep)).collect(),
    })
    .unwrap();
}

fn add_story_in(plan: &mut Plan, story_id: &str, increment: &str) {
    add_story_with(plan, story_id, increment, &[]);
}

fn new_task(task_id: &str, story_id: &str, increment: &str, depends_on: &[&str]) -> NewTask {
    NewTask {
        id: id(task_id),
        story: id(story_id),
        kind: TaskKind::Story,
        increment: id(increment),
        depends_on: depends_on.iter().map(|dep| id(dep)).collect(),
        definition_of_done: vec![id("Criterion-1")],
        covers: Vec::new(),
    }
}

fn add_task_with(plan: &mut Plan, task_id: &str, story_id: &str, increment: &str, deps: &[&str]) {
    plan.add_task(new_task(task_id, story_id, increment, deps))
        .unwrap();
}

fn add_task_in(plan: &mut Plan, task_id: &str, story_id: &str, increment: &str) {
    add_task_with(plan, task_id, story_id, increment, &[]);
}

const SYNTHETIC_WAIT: &str = "synthetic wait";

fn move_task(plan: &mut Plan, task_id: &str, to: TaskState) {
    let path: &[TaskState] = match to {
        Planned => &[],
        InProgress => &[InProgress],
        Verified => &[InProgress, Verified],
        Done => &[InProgress, Verified, Done],
        Waiting => &[Waiting],
        Retired => &[Retired],
    };
    for &step in path {
        let reason = (step == Waiting).then(|| id::<Text>(SYNTHETIC_WAIT));
        plan.change_task_state(&id(task_id), step, reason).unwrap();
    }
}

fn accept(plan: &mut Plan, story_id: &str, result: AcceptanceResult) {
    plan.record_acceptance(&id(story_id), result, Vec::new())
        .unwrap();
}

fn fail_times(plan: &mut Plan, story_id: &str, times: u32) {
    for _ in 0..times {
        accept(plan, story_id, AcceptanceResult::Failed);
    }
}

fn answer_about(plan: &mut Plan, item_key: &str) {
    plan.record_answer(Answer {
        date: id("2026-11-29"),
        agent: id("orchestrator"),
        question: id("Synthetic question?"),
        answer: id("continue"),
        item_key: id(item_key),
        question_id: None,
        approves_plan: false,
    })
    .unwrap();
}

fn new_question(question_id: &str, item_key: &str) -> NewQuestion {
    NewQuestion {
        id: id(question_id),
        item_key: id(item_key),
        text: id("Synthetic question?"),
        options: vec![id("yes"), id("no")],
        default: id("yes"),
    }
}

fn story_ids(plan: &Plan) -> Vec<&str> {
    plan.stories_in_plan_order()
        .iter()
        .map(|story| story.id.as_str())
        .collect()
}

fn task_ids(plan: &Plan) -> Vec<&str> {
    plan.tasks_in_plan_order()
        .iter()
        .map(|task| task.id.as_str())
        .collect()
}

fn increment_order(plan: &Plan) -> Vec<&str> {
    plan.increment_order().iter().map(|i| i.as_str()).collect()
}

fn increments(plan: &Plan) -> Vec<String> {
    plan.increments().iter().map(|i| i.to_string()).collect()
}

fn developer(task_id: &str) -> NextWork {
    NextWork::HandOffToDeveloper(id(task_id))
}

fn tester(task_id: &str) -> NextWork {
    NextWork::HandOffToTester(id(task_id))
}

fn story_acceptance(story_id: &str) -> NextWork {
    NextWork::StoryAcceptance {
        story: id(story_id),
        recheck_requirements: Vec::new(),
    }
}

fn failed(story_id: &str, passes: u32) -> NextWork {
    NextWork::FailedAcceptance {
        story: id(story_id),
        failed_passes: passes,
    }
}

fn story_done(story_id: &str) -> GateLine {
    GateLine::StoryDone(id(story_id))
}

fn increment_done(increment: &str) -> GateLine {
    GateLine::IncrementDone(id(increment))
}

fn approve_plan(plan: &mut Plan) {
    plan.record_answer(Answer {
        date: id("2026-11-29"),
        agent: id("orchestrator"),
        question: id(PLAN_APPROVAL_QUESTION),
        answer: id("approve"),
        item_key: id(PLAN_KEY),
        question_id: None,
        approves_plan: true,
    })
    .unwrap();
}

/// Approved plan with story Story-1 in MVP and one planned task Task-1.
fn approved_one_task() -> Plan {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "MVP");
    add_task_in(&mut plan, "Task-1", "Story-1", "MVP");
    approve_plan(&mut plan);
    plan
}

/// Applies an operation and returns the gate lines of the plans before and after it.
fn gates_of(plan: &mut Plan, operation: impl FnOnce(&mut Plan)) -> Vec<GateLine> {
    let before = plan.clone();
    operation(plan);
    gate_lines(&before, plan)
}

// WFST-FR-00095: story dependencies on a retired story.

#[test]
fn wfst_fr_00095_retiring_a_story_removes_it_from_every_story_dependency() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "MVP");
    add_story_in(&mut plan, "Story-2", "MVP");
    add_story_with(&mut plan, "Story-3", "MVP", &["Story-1", "Story-2"]);
    add_story_with(&mut plan, "Story-4", "Inc-2", &["Story-1"]);
    plan.retire_story(&id("Story-1")).unwrap();
    let deps = |story: &str| plan.story(&id(story)).unwrap().depends_on.clone();
    assert_eq!(deps("Story-3"), vec![id("Story-2")]);
    assert!(deps("Story-4").is_empty());
}

#[test]
fn wfst_fr_00095_retiring_a_deferred_story_removes_it_from_story_dependencies() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "MVP");
    add_story_with(&mut plan, "Story-2", "MVP", &["Story-1"]);
    plan.defer_story(&id("Story-1")).unwrap();
    plan.retire_story(&id("Story-1")).unwrap();
    assert!(plan.story(&id("Story-2")).unwrap().depends_on.is_empty());
}

/// After the dependency is retired, the waiting story can go to acceptance.
#[test]
fn wfst_fr_00095_story_blocked_by_a_retired_story_is_released() {
    let mut plan = approved_one_task();
    add_story_with(&mut plan, "Story-2", "MVP", &["Story-1"]);
    assert!(matches!(plan.next_work(), NextWork::HandOffToDeveloper(_)));
    move_task(&mut plan, "Task-1", Waiting);
    assert!(matches!(plan.next_work(), NextWork::PlanWaiting { .. }));
    plan.retire_story(&id("Story-1")).unwrap();
    assert_eq!(plan.next_work(), story_acceptance("Story-2"));
}

// WFST-FR-00096: a deferred story dependency is not done.

#[test]
fn wfst_fr_00096_deferred_story_dependency_blocks_story_acceptance() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "MVP");
    add_story_with(&mut plan, "Story-2", "MVP", &["Story-1"]);
    approve_plan(&mut plan);
    plan.defer_story(&id("Story-1")).unwrap();
    assert_eq!(
        plan.next_work(),
        NextWork::PlanWaiting {
            tasks: Vec::new(),
            stories: vec![BlockedStory {
                story: id("Story-2"),
                dependencies: vec![(id("Story-1"), StoryState::Deferred)],
            }],
        }
    );
}

/// A brought back and accepted dependency no longer blocks.
#[test]
fn wfst_fr_00096_dependency_brought_back_and_done_releases_the_story() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "MVP");
    add_story_with(&mut plan, "Story-2", "MVP", &["Story-1"]);
    approve_plan(&mut plan);
    plan.defer_story(&id("Story-1")).unwrap();
    plan.bring_back_story(&id("Story-1"), id("MVP")).unwrap();
    assert_eq!(plan.next_work(), story_acceptance("Story-1"));
    accept(&mut plan, "Story-1", AcceptanceResult::Passed);
    assert_eq!(plan.next_work(), story_acceptance("Story-2"));
}

// WFST-FR-00100: first match order, with two branches holding at once.

#[test]
fn wfst_fr_00100_pending_question_wins_over_missing_plan_approval() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "MVP");
    plan.add_question(new_question("Q-1", "Story-1")).unwrap();
    assert!(!plan.is_approved());
    let work = plan.next_work();
    assert!(matches!(work, NextWork::PendingQuestions(_)), "{work:?}");
    assert_eq!(work.signal(), "Ask product owner");
}

#[test]
fn wfst_fr_00100_pending_question_wins_over_every_later_branch() {
    let mut plan = approved_one_task();
    add_story_in(&mut plan, "Story-2", "MVP");
    fail_times(&mut plan, "Story-2", FAILED_PASS_LIMIT);
    plan.add_question(new_question("Q-1", "Task-1")).unwrap();
    assert!(matches!(plan.next_work(), NextWork::PendingQuestions(_)));
}

#[test]
fn wfst_fr_00100_plan_approval_wins_over_failed_acceptance_and_ready_tasks() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "MVP");
    add_story_in(&mut plan, "Story-2", "MVP");
    add_task_in(&mut plan, "Task-1", "Story-2", "MVP");
    fail_times(&mut plan, "Story-1", FAILED_PASS_LIMIT);
    let work = plan.next_work();
    assert_eq!(work, NextWork::PlanApproval);
    assert_eq!(work.signal(), "Ask product owner");
}

#[test]
fn wfst_fr_00100_plan_approval_asked_for_an_empty_plan() {
    assert_eq!(Plan::default().next_work(), NextWork::PlanApproval);
}

#[test]
fn wfst_fr_00100_failed_acceptance_wins_over_story_acceptance_and_tasks() {
    let mut plan = approved_one_task();
    add_story_in(&mut plan, "Story-2", "MVP");
    add_story_in(&mut plan, "Story-3", "MVP");
    fail_times(&mut plan, "Story-3", FAILED_PASS_LIMIT);
    // Story-2 is ready for acceptance and Task-1 can start, yet Story-3 comes first.
    let work = plan.next_work();
    assert_eq!(work, failed("Story-3", 3));
    assert_eq!(work.signal(), "Ask product owner");
}

#[test]
fn wfst_fr_00100_failed_pass_limit_is_three_endpoints_included() {
    assert_eq!(FAILED_PASS_LIMIT, 3);
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "MVP");
    approve_plan(&mut plan);
    fail_times(&mut plan, "Story-1", 2);
    assert_eq!(plan.next_work(), story_acceptance("Story-1"), "two passes");
    fail_times(&mut plan, "Story-1", 1);
    assert_eq!(plan.next_work(), failed("Story-1", 3), "three passes");
    fail_times(&mut plan, "Story-1", 1);
    assert_eq!(plan.next_work(), failed("Story-1", 4), "four passes");
}

/// Stories in plan order: the story of the earlier increment comes first,
/// although it was added later.
#[test]
fn wfst_fr_00100_failed_acceptance_takes_first_story_in_plan_order() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "Inc-1");
    add_story_in(&mut plan, "Story-2", "Inc-2");
    add_story_in(&mut plan, "Story-3", "Inc-1");
    approve_plan(&mut plan);
    fail_times(&mut plan, "Story-2", 5);
    fail_times(&mut plan, "Story-3", 3);
    assert_eq!(plan.next_work(), failed("Story-3", 3));
}

#[test]
fn wfst_fr_00100_failed_acceptance_skips_retired_and_deferred_stories() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "MVP");
    add_story_in(&mut plan, "Story-2", "MVP");
    add_story_in(&mut plan, "Story-3", "MVP");
    approve_plan(&mut plan);
    fail_times(&mut plan, "Story-1", 3);
    fail_times(&mut plan, "Story-2", 3);
    plan.retire_story(&id("Story-1")).unwrap();
    plan.defer_story(&id("Story-2")).unwrap();
    assert_eq!(plan.next_work(), story_acceptance("Story-3"));
}

/// The failed acceptance branch holds for a story in progress as well,
/// for example after the planner added a rework task.
#[test]
fn wfst_fr_00100_failed_acceptance_holds_while_the_story_is_in_progress() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "MVP");
    approve_plan(&mut plan);
    fail_times(&mut plan, "Story-1", 3);
    add_task_in(&mut plan, "Task-1", "Story-1", "MVP");
    move_task(&mut plan, "Task-1", InProgress);
    assert_eq!(plan.next_work(), failed("Story-1", 3));
}

#[test]
fn wfst_fr_00100_story_acceptance_wins_over_a_task_of_an_earlier_increment() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "Inc-1");
    add_task_in(&mut plan, "Task-1", "Story-1", "Inc-1");
    add_story_in(&mut plan, "Story-2", "Inc-2");
    approve_plan(&mut plan);
    let work = plan.next_work();
    assert_eq!(work, story_acceptance("Story-2"));
    assert_eq!(work.signal(), "Story acceptance");
}

#[test]
fn wfst_fr_00100_story_acceptance_takes_first_ready_story_in_plan_order() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "Inc-1");
    add_story_in(&mut plan, "Story-2", "Inc-2");
    add_story_in(&mut plan, "Story-3", "Inc-1");
    add_task_in(&mut plan, "Task-1", "Story-1", "Inc-1");
    approve_plan(&mut plan);
    assert_eq!(plan.next_work(), story_acceptance("Story-3"));
}

#[test]
fn wfst_fr_00100_blocked_story_acceptance_falls_through_to_a_task() {
    let mut plan = approved_one_task();
    add_story_with(&mut plan, "Story-2", "MVP", &["Story-1"]);
    assert_eq!(plan.next_work(), developer("Task-1"));
}

#[test]
fn wfst_fr_00100_blocked_story_falls_through_to_next_unblocked_ready_story() {
    let mut plan = approved_one_task();
    add_story_with(&mut plan, "Story-2", "MVP", &["Story-1"]);
    add_story_in(&mut plan, "Story-3", "MVP");
    assert_eq!(plan.next_work(), story_acceptance("Story-3"));
}

#[test]
fn wfst_fr_00100_story_acceptance_needs_every_dependency_done_not_ready() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "MVP");
    add_story_with(&mut plan, "Story-2", "MVP", &["Story-1"]);
    approve_plan(&mut plan);
    assert_eq!(plan.next_work(), story_acceptance("Story-1"));
    accept(&mut plan, "Story-1", AcceptanceResult::Failed);
    assert_eq!(
        plan.next_work(),
        story_acceptance("Story-1"),
        "Story-1 still first"
    );
    accept(&mut plan, "Story-1", AcceptanceResult::Passed);
    assert_eq!(plan.next_work(), story_acceptance("Story-2"));
}

#[test]
fn wfst_fr_00100_task_with_unfinished_dependency_is_skipped() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "MVP");
    add_task_in(&mut plan, "Task-1", "Story-1", "MVP");
    add_task_with(&mut plan, "Task-2", "Story-1", "MVP", &["Task-1"]);
    add_task_in(&mut plan, "Task-3", "Story-1", "MVP");
    approve_plan(&mut plan);
    move_task(&mut plan, "Task-1", Waiting);
    assert_eq!(plan.next_work(), developer("Task-3"));
    plan.change_task_state(&id("Task-1"), Planned, None)
        .unwrap();
    move_task(&mut plan, "Task-1", Done);
    assert_eq!(plan.next_work(), developer("Task-2"));
}

/// A verified dependency is not done, so its dependent task is skipped.
#[test]
fn wfst_fr_00100_task_with_verified_dependency_is_not_startable() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "Inc-1");
    add_story_in(&mut plan, "Story-2", "Inc-2");
    add_task_in(&mut plan, "Task-1", "Story-2", "Inc-2");
    // Task-2 comes first in plan order, so only its blocked dependency can skip it.
    add_task_with(&mut plan, "Task-2", "Story-1", "Inc-1", &["Task-1"]);
    approve_plan(&mut plan);
    move_task(&mut plan, "Task-1", Verified);
    assert_eq!(plan.next_work(), tester("Task-1"));
}

#[test]
fn wfst_fr_00100_task_order_follows_increment_order_not_added_order() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "Inc-1");
    add_story_in(&mut plan, "Story-2", "Inc-2");
    add_task_in(&mut plan, "Task-1", "Story-2", "Inc-2");
    add_task_in(&mut plan, "Task-2", "Story-1", "Inc-1");
    approve_plan(&mut plan);
    assert_eq!(plan.next_work(), developer("Task-2"));
}

#[test]
fn wfst_fr_00100_plan_waiting_when_an_open_story_remains() {
    let mut plan = approved_one_task();
    move_task(&mut plan, "Task-1", Waiting);
    let work = plan.next_work();
    assert!(matches!(work, NextWork::PlanWaiting { .. }), "{work:?}");
    assert_eq!(work.signal(), "Plan waiting");
}

#[test]
fn wfst_fr_00100_plan_complete_when_every_story_is_done_retired_or_deferred() {
    let mut plan = approved_one_task();
    add_story_in(&mut plan, "Story-2", "MVP");
    add_task_in(&mut plan, "Task-2", "Story-2", "MVP");
    add_story_in(&mut plan, "Story-3", "MVP");
    add_task_in(&mut plan, "Task-3", "Story-3", "MVP");
    move_task(&mut plan, "Task-1", Done);
    accept(&mut plan, "Story-1", AcceptanceResult::Passed);
    plan.retire_story(&id("Story-2")).unwrap();
    plan.defer_story(&id("Story-3")).unwrap();
    let work = plan.next_work();
    assert_eq!(work, NextWork::PlanComplete);
    assert_eq!(work.signal(), "Plan complete");
}

#[test]
fn wfst_fr_00100_plan_complete_for_an_approved_plan_without_stories() {
    let mut plan = Plan::default();
    approve_plan(&mut plan);
    assert_eq!(plan.next_work(), NextWork::PlanComplete);
}

// WFST-FR-00101 and WFST-FR-00102: developer or tester by task state.

#[test]
fn wfst_fr_00101_planned_task_goes_to_developer() {
    let plan = approved_one_task();
    let work = plan.next_work();
    assert_eq!(work, developer("Task-1"));
    assert_eq!(work.signal(), "Hand off to developer");
}

#[test]
fn wfst_fr_00101_in_progress_task_goes_to_developer() {
    let mut plan = approved_one_task();
    move_task(&mut plan, "Task-1", InProgress);
    assert_eq!(plan.next_work(), developer("Task-1"));
}

#[test]
fn wfst_fr_00102_verified_task_goes_to_tester() {
    let mut plan = approved_one_task();
    move_task(&mut plan, "Task-1", Verified);
    let work = plan.next_work();
    assert_eq!(work, tester("Task-1"));
    assert_eq!(work.signal(), "Hand off to tester");
}

/// The first startable task in plan order decides the signal, whatever its state.
#[test]
fn wfst_fr_00102_first_task_in_plan_order_decides_developer_or_tester() {
    let mut plan = approved_one_task();
    add_task_in(&mut plan, "Task-2", "Story-1", "MVP");
    move_task(&mut plan, "Task-2", Verified);
    assert_eq!(plan.next_work(), developer("Task-1"));
    move_task(&mut plan, "Task-1", Waiting);
    assert_eq!(plan.next_work(), tester("Task-2"));
}

// WFST-FR-00103 to WFST-FR-00107: data of each answer.

#[test]
fn wfst_fr_00103_lists_every_pending_question_in_added_order_with_fields() {
    let mut plan = Plan::default();
    approve_plan(&mut plan);
    let questions = [
        new_question("Q-2", "Task-1"),
        NewQuestion {
            id: id("Q-1"),
            item_key: id(PLAN_KEY),
            text: id("Approve the re-plan?"),
            options: vec![id("approve"), id("reject"), id("discuss")],
            default: id("discuss"),
        },
        new_question("Q-3", "Story-1"),
    ];
    for question in &questions {
        plan.add_question(question.clone()).unwrap();
    }
    let NextWork::PendingQuestions(listed) = plan.next_work() else {
        panic!("expected pending questions");
    };
    assert_eq!(listed.len(), questions.len());
    for (listed, asked) in listed.iter().zip(&questions) {
        assert_eq!(listed.id, asked.id);
        assert_eq!(listed.item_key, asked.item_key);
        assert_eq!(listed.text, asked.text);
        assert_eq!(listed.options, asked.options);
        assert_eq!(listed.default, asked.default);
    }
}

#[test]
fn wfst_fr_00103_answered_question_leaves_the_list() {
    let mut plan = Plan::default();
    approve_plan(&mut plan);
    plan.add_question(new_question("Q-1", "Task-1")).unwrap();
    plan.add_question(new_question("Q-2", "Task-2")).unwrap();
    plan.record_answer(Answer {
        question_id: Some(id("Q-1")),
        ..answer_for("Task-1")
    })
    .unwrap();
    let NextWork::PendingQuestions(listed) = plan.next_work() else {
        panic!("expected pending questions");
    };
    let ids: Vec<&str> = listed.iter().map(|q| q.id.as_str()).collect();
    assert_eq!(ids, ["Q-2"]);
    plan.record_answer(Answer {
        question_id: Some(id("Q-2")),
        ..answer_for("Task-2")
    })
    .unwrap();
    assert_eq!(plan.next_work(), NextWork::PlanComplete);
}

fn answer_for(item_key: &str) -> Answer {
    Answer {
        date: id("2026-11-29"),
        agent: id("orchestrator"),
        question: id("Synthetic question?"),
        answer: id("yes"),
        item_key: id(item_key),
        question_id: None,
        approves_plan: false,
    }
}

/// The plan approval question is fixed, so two different plans get the same question.
#[test]
fn wfst_fr_00104_plan_approval_question_is_fixed() {
    let empty = Plan::default();
    let mut other = Plan::default();
    add_story_in(&mut other, "Story-1", "Inc-9");
    add_task_in(&mut other, "Task-1", "Story-1", "Inc-9");
    assert_eq!(empty.next_work(), NextWork::PlanApproval);
    assert_eq!(other.next_work(), NextWork::PlanApproval);
    assert_eq!(PLAN_KEY, "plan");
    assert!(PLAN_APPROVAL_QUESTION.parse::<Text>().is_ok());
    assert_eq!(PLAN_APPROVAL_OPTIONS, ["approve", "reject"]);
    assert_eq!(PLAN_APPROVAL_DEFAULT, "approve");
    assert!(PLAN_APPROVAL_OPTIONS.contains(&PLAN_APPROVAL_DEFAULT));
}

#[test]
fn wfst_fr_00105_failed_acceptance_carries_story_passes_options_and_default() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "GEDT-STORY-00004", "MVP");
    approve_plan(&mut plan);
    fail_times(&mut plan, "GEDT-STORY-00004", 3);
    assert_eq!(plan.next_work(), failed("GEDT-STORY-00004", 3));
    assert_eq!(FAILED_ACCEPTANCE_OPTIONS, ["continue", "wait", "stop"]);
    assert_eq!(FAILED_ACCEPTANCE_DEFAULT, "continue");
}

/// WFST-FR-00199 through the next work: the answer about the story clears the question.
#[test]
fn wfst_fr_00105_answer_about_the_story_clears_the_failed_acceptance_question() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "MVP");
    approve_plan(&mut plan);
    fail_times(&mut plan, "Story-1", 3);
    answer_about(&mut plan, "Story-1");
    assert_eq!(plan.next_work(), story_acceptance("Story-1"));
}

#[test]
fn wfst_fr_00106_story_acceptance_carries_story_and_recheck_ids() {
    let mut plan = Plan::default();
    for req in ["Req-1", "Req-2"] {
        plan.set_requirement_status(id(req), "draft".parse().unwrap(), None)
            .unwrap();
        plan.set_requirement_status(id(req), "approved".parse().unwrap(), None)
            .unwrap();
    }
    add_story_in(&mut plan, "Story-1", "MVP");
    approve_plan(&mut plan);
    plan.reopen_acceptance(&id("Story-1"), vec![id("Req-2"), id("Req-1")])
        .unwrap();
    assert_eq!(
        plan.next_work(),
        NextWork::StoryAcceptance {
            story: id("Story-1"),
            recheck_requirements: vec![id("Req-2"), id("Req-1")],
        }
    );
}

#[test]
fn wfst_fr_00107_hand_off_carries_the_task_id() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "MVP");
    add_task_in(&mut plan, "GEDT-Task-42", "Story-1", "MVP");
    approve_plan(&mut plan);
    assert_eq!(plan.next_work(), developer("GEDT-Task-42"));
    move_task(&mut plan, "GEDT-Task-42", Verified);
    assert_eq!(plan.next_work(), tester("GEDT-Task-42"));
}

// WFST-FR-00108 and WFST-FR-00109: the Plan waiting answer.

#[test]
fn wfst_fr_00108_names_each_open_task_with_wait_reason_or_blocking_dependency() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "MVP");
    add_task_in(&mut plan, "Task-1", "Story-1", "MVP");
    add_task_with(&mut plan, "Task-2", "Story-1", "MVP", &["Task-1"]);
    add_task_in(&mut plan, "Task-3", "Story-1", "MVP");
    add_task_with(&mut plan, "Task-4", "Story-1", "MVP", &["Task-3", "Task-1"]);
    add_task_in(&mut plan, "Task-5", "Story-1", "MVP");
    add_task_in(&mut plan, "Task-6", "Story-1", "MVP");
    approve_plan(&mut plan);
    move_task(&mut plan, "Task-1", Waiting);
    move_task(&mut plan, "Task-3", Done);
    move_task(&mut plan, "Task-5", Done);
    move_task(&mut plan, "Task-6", Retired);
    let wait = Blocker::WaitReason(id(SYNTHETIC_WAIT));
    let blocked_by_t1 = Blocker::Dependencies(vec![(id("Task-1"), Waiting)]);
    assert_eq!(
        plan.next_work(),
        NextWork::PlanWaiting {
            tasks: vec![
                BlockedTask {
                    task: id("Task-1"),
                    blocker: wait,
                },
                BlockedTask {
                    task: id("Task-2"),
                    blocker: blocked_by_t1.clone(),
                },
                BlockedTask {
                    task: id("Task-4"),
                    blocker: blocked_by_t1,
                },
            ],
            stories: Vec::new(),
        }
    );
}

/// A blocked task names only the dependencies that are not done.
#[test]
fn wfst_fr_00108_names_every_unfinished_dependency_with_its_state() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "MVP");
    add_task_in(&mut plan, "Task-1", "Story-1", "MVP");
    add_task_in(&mut plan, "Task-2", "Story-1", "MVP");
    add_task_in(&mut plan, "Task-3", "Story-1", "MVP");
    add_task_with(
        &mut plan,
        "Task-4",
        "Story-1",
        "MVP",
        &["Task-1", "Task-2", "Task-3"],
    );
    approve_plan(&mut plan);
    move_task(&mut plan, "Task-1", Waiting);
    move_task(&mut plan, "Task-2", Done);
    move_task(&mut plan, "Task-3", Waiting);
    let NextWork::PlanWaiting { tasks, .. } = plan.next_work() else {
        panic!("expected plan waiting");
    };
    let t4 = tasks.iter().find(|t| t.task.as_str() == "Task-4").unwrap();
    assert_eq!(
        t4.blocker,
        Blocker::Dependencies(vec![(id("Task-1"), Waiting), (id("Task-3"), Waiting)])
    );
}

/// Tasks are named in plan order, by increment first.
#[test]
fn wfst_fr_00108_names_tasks_in_plan_order() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "Inc-1");
    add_story_in(&mut plan, "Story-2", "Inc-2");
    add_task_in(&mut plan, "Task-1", "Story-2", "Inc-2");
    add_task_in(&mut plan, "Task-2", "Story-1", "Inc-1");
    approve_plan(&mut plan);
    move_task(&mut plan, "Task-1", Waiting);
    move_task(&mut plan, "Task-2", Waiting);
    let NextWork::PlanWaiting { tasks, .. } = plan.next_work() else {
        panic!("expected plan waiting");
    };
    let named: Vec<&str> = tasks.iter().map(|t| t.task.as_str()).collect();
    assert_eq!(named, ["Task-2", "Task-1"]);
}

#[test]
fn wfst_fr_00109_names_ready_story_with_each_unfinished_dependency_and_state() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "MVP");
    add_task_in(&mut plan, "Task-1", "Story-1", "MVP");
    add_story_in(&mut plan, "Story-2", "MVP");
    add_story_in(&mut plan, "Story-3", "MVP");
    add_story_with(
        &mut plan,
        "Story-4",
        "MVP",
        &["Story-1", "Story-2", "Story-3"],
    );
    approve_plan(&mut plan);
    move_task(&mut plan, "Task-1", Waiting);
    accept(&mut plan, "Story-2", AcceptanceResult::Passed);
    plan.defer_story(&id("Story-3")).unwrap();
    assert_eq!(
        plan.next_work(),
        NextWork::PlanWaiting {
            tasks: vec![BlockedTask {
                task: id("Task-1"),
                blocker: Blocker::WaitReason(id(SYNTHETIC_WAIT)),
            }],
            stories: vec![BlockedStory {
                story: id("Story-4"),
                dependencies: vec![
                    (id("Story-1"), StoryState::Waiting),
                    (id("Story-3"), StoryState::Deferred),
                ],
            }],
        }
    );
}

/// A blocked story whose dependency is itself a blocked ready story names that state.
#[test]
fn wfst_fr_00109_names_ready_dependency_and_skips_open_stories_that_are_not_ready() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "MVP");
    add_task_in(&mut plan, "Task-1", "Story-1", "MVP");
    add_story_with(&mut plan, "Story-2", "MVP", &["Story-1"]);
    add_story_with(&mut plan, "Story-3", "MVP", &["Story-2"]);
    approve_plan(&mut plan);
    move_task(&mut plan, "Task-1", Waiting);
    let NextWork::PlanWaiting { stories, .. } = plan.next_work() else {
        panic!("expected plan waiting");
    };
    assert_eq!(
        stories,
        vec![
            BlockedStory {
                story: id("Story-2"),
                dependencies: vec![(id("Story-1"), StoryState::Waiting)],
            },
            BlockedStory {
                story: id("Story-3"),
                dependencies: vec![(id("Story-2"), StoryState::ReadyForAcceptance)],
            },
        ]
    );
}

#[test]
fn wfst_fr_00110_plan_complete_carries_only_the_signal() {
    let mut plan = Plan::default();
    approve_plan(&mut plan);
    let work = plan.next_work();
    assert_eq!(work, NextWork::PlanComplete);
    assert_eq!(format!("{work:?}"), "PlanComplete");
    assert_eq!(work.signal(), "Plan complete");
}

// WFST-FR-00191 and WFST-FR-00192: gate lines from the plans before and after.

#[test]
fn wfst_fr_00191_story_done_line_when_acceptance_passes() {
    let mut plan = approved_one_task();
    add_story_in(&mut plan, "Story-2", "MVP");
    add_task_in(&mut plan, "Task-2", "Story-2", "MVP");
    move_task(&mut plan, "Task-1", Done);
    let lines = gates_of(&mut plan, |p| {
        accept(p, "Story-1", AcceptanceResult::Passed)
    });
    assert_eq!(lines, [story_done("Story-1")]);
}

#[test]
fn wfst_fr_00191_no_line_when_no_story_becomes_done() {
    let mut plan = approved_one_task();
    assert!(gates_of(&mut plan, |p| move_task(p, "Task-1", Done)).is_empty());
    assert!(
        gates_of(&mut plan, |p| accept(
            p,
            "Story-1",
            AcceptanceResult::Failed
        ))
        .is_empty()
    );
    assert!(gates_of(&mut plan, |_| {}).is_empty(), "no change");
    assert!(
        gates_of(&mut plan, |p| {
            p.add_task(new_task("plan", "Story-1", "MVP", &[]))
                .unwrap_err();
        })
        .is_empty(),
        "refused command"
    );
}

/// A story that was done before the command gives no second line.
#[test]
fn wfst_fr_00191_story_done_before_and_after_gives_no_line() {
    let mut plan = approved_one_task();
    add_story_in(&mut plan, "Story-2", "Inc-2");
    move_task(&mut plan, "Task-1", Done);
    accept(&mut plan, "Story-1", AcceptanceResult::Passed);
    let lines = gates_of(&mut plan, |p| answer_about(p, "Story-1"));
    assert!(lines.is_empty(), "{lines:?}");
}

/// A story that is done again after a re-opened acceptance gets a new line.
#[test]
fn wfst_fr_00191_story_done_again_after_reopen_gives_a_new_line() {
    let mut plan = approved_one_task();
    add_story_in(&mut plan, "Story-2", "MVP");
    move_task(&mut plan, "Task-1", Done);
    accept(&mut plan, "Story-1", AcceptanceResult::Passed);
    plan.reopen_acceptance(&id("Story-1"), Vec::new()).unwrap();
    let lines = gates_of(&mut plan, |p| {
        accept(p, "Story-1", AcceptanceResult::Passed)
    });
    assert_eq!(lines, [story_done("Story-1")]);
}

/// Several stories done between the two plans are listed in plan order, not added order.
#[test]
fn wfst_fr_00191_story_done_lines_follow_plan_order() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "Inc-1");
    add_story_in(&mut plan, "Story-2", "Inc-2");
    add_story_in(&mut plan, "Story-3", "Inc-1");
    add_story_in(&mut plan, "Story-4", "Inc-1");
    add_story_in(&mut plan, "Story-5", "Inc-2");
    approve_plan(&mut plan);
    let lines = gates_of(&mut plan, |p| {
        for story in ["Story-2", "Story-3", "Story-1"] {
            accept(p, story, AcceptanceResult::Passed);
        }
    });
    assert_eq!(
        lines,
        [
            story_done("Story-1"),
            story_done("Story-3"),
            story_done("Story-2")
        ]
    );
}

#[test]
fn wfst_fr_00192_increment_done_line_after_story_done_line() {
    let mut plan = approved_one_task();
    move_task(&mut plan, "Task-1", Done);
    let lines = gates_of(&mut plan, |p| {
        accept(p, "Story-1", AcceptanceResult::Passed)
    });
    assert_eq!(lines, [story_done("Story-1"), increment_done("MVP")]);
}

/// Every Story done line comes before every Increment done line,
/// each group in plan order.
#[test]
fn wfst_fr_00192_increment_lines_follow_every_story_line_in_plan_order() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "Inc-2");
    add_story_in(&mut plan, "Story-2", "Inc-1");
    add_story_in(&mut plan, "Story-3", "Inc-2");
    approve_plan(&mut plan);
    let lines = gates_of(&mut plan, |p| {
        for story in ["Story-3", "Story-2", "Story-1"] {
            accept(p, story, AcceptanceResult::Passed);
        }
    });
    assert_eq!(
        lines,
        [
            story_done("Story-1"),
            story_done("Story-3"),
            story_done("Story-2"),
            increment_done("Inc-2"),
            increment_done("Inc-1"),
        ]
    );
}

#[test]
fn wfst_fr_00192_no_increment_line_while_a_story_in_it_is_open() {
    let mut plan = approved_one_task();
    add_story_in(&mut plan, "Story-2", "MVP");
    move_task(&mut plan, "Task-1", Done);
    let lines = gates_of(&mut plan, |p| {
        accept(p, "Story-1", AcceptanceResult::Passed)
    });
    assert_eq!(lines, [story_done("Story-1")]);
}

/// Retiring the last open story makes the increment done without a Story done line.
#[test]
fn wfst_fr_00192_retiring_the_last_open_story_gives_increment_done() {
    let mut plan = approved_one_task();
    add_story_in(&mut plan, "Story-2", "MVP");
    add_task_in(&mut plan, "Task-2", "Story-2", "MVP");
    move_task(&mut plan, "Task-1", Done);
    accept(&mut plan, "Story-1", AcceptanceResult::Passed);
    let lines = gates_of(&mut plan, |p| p.retire_story(&id("Story-2")).unwrap());
    assert_eq!(lines, [increment_done("MVP")]);
}

/// Deferring the last open story takes it out of the increment, which is then done.
#[test]
fn wfst_fr_00192_deferring_the_last_open_story_gives_increment_done() {
    let mut plan = approved_one_task();
    add_story_in(&mut plan, "Story-2", "MVP");
    add_task_in(&mut plan, "Task-2", "Story-2", "MVP");
    move_task(&mut plan, "Task-1", Done);
    accept(&mut plan, "Story-1", AcceptanceResult::Passed);
    let lines = gates_of(&mut plan, |p| p.defer_story(&id("Story-2")).unwrap());
    assert_eq!(lines, [increment_done("MVP")]);
}

#[test]
fn wfst_fr_00192_no_line_for_an_increment_whose_stories_are_all_retired() {
    let mut plan = approved_one_task();
    add_story_in(&mut plan, "Story-2", "Inc-2");
    add_story_in(&mut plan, "Story-3", "Inc-2");
    plan.retire_story(&id("Story-2")).unwrap();
    let lines = gates_of(&mut plan, |p| p.retire_story(&id("Story-3")).unwrap());
    assert!(lines.is_empty(), "{lines:?}");
    assert!(gates_of(&mut plan, |p| p.retire_story(&id("Story-1")).unwrap()).is_empty());
}

#[test]
fn wfst_fr_00192_increment_done_before_and_after_gives_no_line() {
    let mut plan = approved_one_task();
    move_task(&mut plan, "Task-1", Done);
    accept(&mut plan, "Story-1", AcceptanceResult::Passed);
    add_story_in(&mut plan, "Story-2", "Inc-2");
    let lines = gates_of(&mut plan, |p| p.retire_story(&id("Story-2")).unwrap());
    assert!(
        lines.is_empty(),
        "MVP stays done, Inc-2 is all retired: {lines:?}"
    );
}

/// An increment done again after it was re-opened gets a new line.
#[test]
fn wfst_fr_00192_increment_done_again_gives_a_new_line() {
    let mut plan = approved_one_task();
    move_task(&mut plan, "Task-1", Done);
    accept(&mut plan, "Story-1", AcceptanceResult::Passed);
    add_story_in(&mut plan, "Story-2", "MVP");
    let lines = gates_of(&mut plan, |p| {
        accept(p, "Story-2", AcceptanceResult::Passed)
    });
    assert_eq!(lines, [story_done("Story-2"), increment_done("MVP")]);
}

// WFST-FR-00114 to WFST-FR-00116: plan order.

#[test]
fn wfst_fr_00114_increments_ordered_by_first_naming_story() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "Inc-2");
    add_story_in(&mut plan, "Story-2", "Inc-1");
    add_story_in(&mut plan, "Story-3", "Inc-2");
    add_story_in(&mut plan, "Story-4", "Inc-3");
    assert_eq!(increment_order(&plan), ["Inc-2", "Inc-1", "Inc-3"]);
    assert_eq!(increments(&plan), ["Inc-2", "Inc-1", "Inc-3"]);
}

/// The first naming counts, even after no story names the increment for a while.
#[test]
fn wfst_fr_00114_increment_keeps_its_place_after_its_stories_leave_and_return() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "Inc-1");
    add_story_in(&mut plan, "Story-2", "Inc-2");
    plan.defer_story(&id("Story-1")).unwrap();
    assert_eq!(increments(&plan), ["Inc-2"]);
    plan.bring_back_story(&id("Story-1"), id("Inc-1")).unwrap();
    assert_eq!(increments(&plan), ["Inc-1", "Inc-2"]);
    add_story_in(&mut plan, "Story-3", "Inc-2");
    plan.defer_story(&id("Story-1")).unwrap();
    add_story_in(&mut plan, "Story-4", "Inc-1");
    assert_eq!(increments(&plan), ["Inc-1", "Inc-2"]);
}

#[test]
fn wfst_fr_00114_bring_back_into_a_new_increment_places_it_last() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "Inc-1");
    add_story_in(&mut plan, "Story-2", "Inc-2");
    plan.defer_story(&id("Story-1")).unwrap();
    plan.bring_back_story(&id("Story-1"), id("Inc-3")).unwrap();
    assert_eq!(increment_order(&plan), ["Inc-1", "Inc-2", "Inc-3"]);
    assert_eq!(increments(&plan), ["Inc-2", "Inc-3"]);
}

/// A refused story or a refused bring back names no increment.
#[test]
fn wfst_fr_00114_refused_operations_name_no_increment() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "Inc-1");
    plan.add_story(NewStory {
        id: id("Story-1"),
        increment: id("Inc-2"),
        depends_on: Vec::new(),
    })
    .unwrap_err();
    plan.add_story(NewStory {
        id: id("Story-2"),
        increment: id("Inc-3"),
        depends_on: vec![id("Story-9")],
    })
    .unwrap_err();
    plan.bring_back_story(&id("Story-1"), id("Inc-4"))
        .unwrap_err();
    add_story_in(&mut plan, "Story-3", "Inc-5");
    assert_eq!(increment_order(&plan), ["Inc-1", "Inc-5"]);
}

#[test]
fn wfst_fr_00115_stories_by_increment_then_added_order() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "Inc-1");
    add_story_in(&mut plan, "Story-2", "Inc-2");
    add_story_in(&mut plan, "Story-3", "Inc-1");
    add_story_in(&mut plan, "Story-4", "Inc-3");
    add_story_in(&mut plan, "Story-5", "Inc-2");
    assert_eq!(
        story_ids(&plan),
        ["Story-1", "Story-3", "Story-2", "Story-5", "Story-4"]
    );
}

#[test]
fn wfst_fr_00115_stories_without_increment_come_last_in_added_order() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "Inc-1");
    add_story_in(&mut plan, "Story-2", "Inc-2");
    add_story_in(&mut plan, "Story-3", "Inc-1");
    add_story_in(&mut plan, "Story-4", "Inc-2");
    plan.defer_story(&id("Story-3")).unwrap();
    plan.defer_story(&id("Story-1")).unwrap();
    assert_eq!(
        story_ids(&plan),
        ["Story-2", "Story-4", "Story-1", "Story-3"]
    );
}

/// A story brought back into an earlier increment moves there, in its added place.
#[test]
fn wfst_fr_00115_brought_back_story_takes_its_new_increment_place() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "Inc-1");
    add_story_in(&mut plan, "Story-2", "Inc-2");
    add_story_in(&mut plan, "Story-3", "Inc-1");
    plan.defer_story(&id("Story-2")).unwrap();
    plan.bring_back_story(&id("Story-2"), id("Inc-1")).unwrap();
    assert_eq!(story_ids(&plan), ["Story-1", "Story-2", "Story-3"]);
}

#[test]
fn wfst_fr_00116_tasks_by_increment_then_added_order() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "Inc-1");
    add_story_in(&mut plan, "Story-2", "Inc-2");
    add_task_in(&mut plan, "Task-1", "Story-2", "Inc-2");
    add_task_in(&mut plan, "Task-2", "Story-1", "Inc-1");
    add_task_in(&mut plan, "Task-3", "Story-2", "Inc-2");
    add_task_in(&mut plan, "Task-4", "Story-1", "Inc-1");
    assert_eq!(task_ids(&plan), ["Task-2", "Task-4", "Task-1", "Task-3"]);
}

/// The task increment decides, not the increment of its story.
#[test]
fn wfst_fr_00116_task_increment_decides_its_place() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "Inc-1");
    add_story_in(&mut plan, "Story-2", "Inc-2");
    add_task_in(&mut plan, "Task-1", "Story-1", "Inc-2");
    add_task_in(&mut plan, "Task-2", "Story-2", "Inc-1");
    assert_eq!(task_ids(&plan), ["Task-2", "Task-1"]);
}

#[test]
fn wfst_fr_00117_refuses_task_whose_increment_no_story_ever_named() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "MVP");
    let refusal = assert_refused_unchanged(&mut plan, |p| {
        p.add_task(new_task("Task-1", "Story-1", "Inc-9", &[]))
    });
    assert_eq!(
        refusal,
        Refusal::UnnamedIncrement {
            task: id("Task-1"),
            increment: id("Inc-9"),
        }
    );
}

/// After its only story is deferred, no story names the increment any more.
#[test]
fn wfst_fr_00117_refuses_task_whose_increment_lost_its_last_story() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "MVP");
    add_story_in(&mut plan, "Story-2", "Inc-2");
    plan.defer_story(&id("Story-2")).unwrap();
    let refusal = assert_refused_unchanged(&mut plan, |p| {
        p.add_task(new_task("Task-1", "Story-1", "Inc-2", &[]))
    });
    assert!(matches!(refusal, Refusal::UnnamedIncrement { .. }));
}

#[test]
fn wfst_fr_00117_accepts_task_whose_increment_another_story_names() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "MVP");
    add_story_in(&mut plan, "Story-2", "Inc-2");
    plan.add_task(new_task("Task-1", "Story-1", "Inc-2", &[]))
        .unwrap();
}

fn assert_refused_unchanged(
    plan: &mut Plan,
    operation: impl FnOnce(&mut Plan) -> Result<(), Refusal>,
) -> Refusal {
    let before = plan.clone();
    let refusal = operation(plan).expect_err("operation must be refused");
    assert_eq!(*plan, before, "a refused operation changed the plan");
    refusal
}

/// A retired story keeps its increment, so the increment is still named,
/// and a task of an active story may name it.
#[test]
fn wfst_fr_00117_accepts_task_whose_increment_only_a_retired_story_names() {
    let mut plan = Plan::default();
    add_story_in(&mut plan, "Story-1", "MVP");
    add_story_in(&mut plan, "Story-2", "Inc-2");
    plan.retire_story(&id("Story-2")).unwrap();
    add_task_in(&mut plan, "Task-1", "Story-1", "Inc-2");
    assert!(plan.task(&id("Task-1")).is_some());
}
