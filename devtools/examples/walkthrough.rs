//! Walks one small plan through the workflow state machine and prints each step.
//!
//! Run with `cargo run --example walkthrough` from the `devtools` directory.
//! Each refused step prints the reason the tool would write to standard error.

use devtools::id::{IncrementId, PLAN_KEY, RequirementId, StoryId};
use devtools::model::{AcceptanceResult, Answer, RequirementStatus, TaskKind, TaskState};
use devtools::next;
use devtools::plan::{NewStory, NewTask, Plan};
use devtools::refusal::Refusal;

fn main() {
    let mut plan = Plan::default();
    let mvp = increment("MVP");
    let story_1 = story("Story-1");
    let req_1 = requirement("Req-1");

    step(
        "approve requirement Req-1",
        plan.set_requirement_status(req_1.clone(), RequirementStatus::Approved, None),
    );
    step(
        "add story Story-1 to MVP",
        plan.add_story(NewStory {
            id: story_1.clone(),
            increment: mvp.clone(),
            depends_on: Vec::new(),
        }),
    );
    step(
        "add task Task-1",
        plan.add_task(new_task("Task-1", &[], &req_1)),
    );
    step(
        "add task Task-2, depends on Task-1",
        plan.add_task(new_task("Task-2", &["Task-1"], &req_1)),
    );
    show(&plan, &story_1, &mvp, &req_1);

    step(
        "start Task-1 before plan approval",
        change(&mut plan, "Task-1", TaskState::InProgress),
    );
    step(
        "record plan approval",
        plan.record_answer(Answer {
            date: parse("2026-11-29"),
            agent: parse("orchestrator"),
            question: parse(next::PLAN_APPROVAL_QUESTION),
            answer: parse("Approved."),
            item_key: parse(PLAN_KEY),
            question_id: None,
            approves_plan: true,
        }),
    );
    step(
        "start Task-2 while Task-1 is not done",
        change(&mut plan, "Task-2", TaskState::InProgress),
    );

    for task in ["Task-1", "Task-2"] {
        for to in [TaskState::InProgress, TaskState::Verified, TaskState::Done] {
            step(&format!("move {task} to {to}"), change(&mut plan, task, to));
        }
    }
    show(&plan, &story_1, &mvp, &req_1);

    step(
        "record a failed acceptance pass",
        plan.record_acceptance(&story_1, AcceptanceResult::Failed, Vec::new()),
    );
    step(
        "record a passed acceptance pass",
        plan.record_acceptance(&story_1, AcceptanceResult::Passed, Vec::new()),
    );
    show(&plan, &story_1, &mvp, &req_1);

    step(
        "move done Task-1 back to in-progress",
        change(&mut plan, "Task-1", TaskState::InProgress),
    );
}

fn step(description: &str, result: Result<(), Refusal>) {
    match result {
        Ok(()) => println!("ok       {description}"),
        Err(refusal) => println!("refused  {description}: {refusal}"),
    }
}

fn show(plan: &Plan, story: &StoryId, increment: &IncrementId, requirement: &RequirementId) {
    let story_state = plan.story_state(story).expect("story exists");
    let increment_done = plan.increment_done(increment).expect("a story names it");
    let coverage = plan.coverage(requirement).expect("requirement approved");
    println!(
        "  state: story {story} {story_state}, increment {increment} done {increment_done}, \
         requirement {requirement} implemented {} verified {}",
        coverage.implemented, coverage.verified
    );
    println!("  next work: {:?}", plan.next_work());
}

fn change(plan: &mut Plan, task: &str, to: TaskState) -> Result<(), Refusal> {
    plan.change_task_state(&parse(task), to, None)
}

fn new_task(id: &str, depends_on: &[&str], covers: &RequirementId) -> NewTask {
    NewTask {
        id: parse(id),
        story: story("Story-1"),
        kind: TaskKind::Story,
        increment: increment("MVP"),
        depends_on: depends_on.iter().map(|dep| parse(dep)).collect(),
        definition_of_done: vec![parse("AC-1")],
        covers: vec![covers.clone()],
    }
}

fn story(id: &str) -> StoryId {
    parse(id)
}

fn increment(id: &str) -> IncrementId {
    parse(id)
}

fn requirement(id: &str) -> RequirementId {
    parse(id)
}

/// The identifiers in this example are fixed and valid, so a parse failure is a bug here.
fn parse<T: std::str::FromStr<Err = Refusal>>(value: &str) -> T {
    value
        .parse()
        .unwrap_or_else(|refusal| panic!("invalid example ID {value}: {refusal}"))
}
