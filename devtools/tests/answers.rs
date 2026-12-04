//! Product owner answers, pending questions, and plan approval, through the public API.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`:
//! WFST-FR-00041, WFST-FR-00199, WFST-FR-00120 to WFST-FR-00129,
//! and the in-memory part of WFST-AR-00013 for each refusal.
//! Each test name starts with the requirement ID it verifies.
//! All data is synthetic.

use std::fmt::Debug;
use std::str::FromStr;

use devtools::id::{ItemKey, PLAN_KEY, QuestionId, Text};
use devtools::model::{
    AcceptanceResult, Answer, Question, RequirementStatus, StoryPlacement, TaskKind, TaskState,
};
use devtools::next::NextWork;
use devtools::plan::{NewQuestion, NewStory, NewTask, Plan};
use devtools::refusal::Refusal;

fn id<T: FromStr>(value: &str) -> T
where
    T::Err: Debug,
{
    value.parse().unwrap()
}

fn texts(values: &[&str]) -> Vec<Text> {
    values.iter().map(|value| id(value)).collect()
}

fn new_question(question_id: &str, item_key: &str) -> NewQuestion {
    NewQuestion {
        id: id(question_id),
        item_key: id(item_key),
        text: id(&format!(
            "Synthetic question {question_id} about {item_key}?"
        )),
        options: texts(&["yes", "no"]),
        default: id("yes"),
    }
}

fn ask(plan: &mut Plan, question_id: &str, item_key: &str) {
    plan.add_question(new_question(question_id, item_key))
        .unwrap();
}

fn answer(item_key: &str, question_id: Option<&str>, approves_plan: bool) -> Answer {
    Answer {
        date: id("2026-11-29"),
        agent: id("orchestrator"),
        question: id("Synthetic question?"),
        answer: id("Synthetic answer."),
        item_key: id(item_key),
        question_id: question_id.map(id),
        approves_plan,
    }
}

fn add_story(plan: &mut Plan, story_id: &str) {
    plan.add_story(NewStory {
        id: id(story_id),
        increment: id("MVP"),
        depends_on: Vec::new(),
    })
    .unwrap();
}

fn new_task(task_id: &str, story_id: &str) -> NewTask {
    NewTask {
        id: id(task_id),
        story: id(story_id),
        kind: TaskKind::Story,
        increment: id("MVP"),
        depends_on: Vec::new(),
        definition_of_done: vec![id("Criterion-1")],
        covers: Vec::new(),
    }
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

fn question_ids(plan: &Plan) -> Vec<&str> {
    plan.questions().iter().map(|q| q.id.as_str()).collect()
}

/// Records failed acceptance passes on a story without tasks,
/// which is ready for acceptance.
fn fail_acceptance(plan: &mut Plan, story_id: &str, times: u32) {
    for _ in 0..times {
        plan.record_acceptance(&id(story_id), AcceptanceResult::Failed, Vec::new())
            .unwrap();
    }
}

fn failed_passes(plan: &Plan, story_id: &str) -> u32 {
    plan.story(&id(story_id)).unwrap().failed_acceptance_passes
}

fn approve_plan(plan: &mut Plan) {
    plan.record_answer(answer(PLAN_KEY, None, true)).unwrap();
}

#[test]
fn wfst_fr_00041_answers_every_recorded_answer_for_an_item_key_in_order() {
    let mut plan = Plan::default();
    let mut first = answer("Task-1", None, false);
    first.answer = id("First.");
    let mut second = answer("Task-1", None, false);
    second.answer = id("Second.");
    plan.record_answer(first.clone()).unwrap();
    plan.record_answer(answer("Task-2", None, false)).unwrap();
    plan.record_answer(second.clone()).unwrap();

    assert_eq!(plan.answers_for(&id("Task-1")), vec![&first, &second]);
    assert_eq!(plan.answers_for(&id("Task-2")).len(), 1);
    assert!(plan.answers_for(&id("Task-3")).is_empty(), "never answered");
}

/// Item keys compare exactly, so a key that only shares a prefix settles nothing.
#[test]
fn wfst_fr_00041_item_key_match_is_exact() {
    let mut plan = Plan::default();
    plan.record_answer(answer("Task-1", None, false)).unwrap();
    assert!(plan.answers_for(&id("Task-10")).is_empty());
    assert!(plan.answers_for(&id("task-1")).is_empty());
}

#[test]
fn wfst_fr_00041_answer_that_settles_a_question_is_answered_for_its_item_key() {
    let mut plan = Plan::default();
    ask(&mut plan, "Q-1", "GEDT-FR-00012");
    plan.record_answer(answer("GEDT-FR-00012", Some("Q-1"), false))
        .unwrap();
    let found = plan.answers_for(&id("GEDT-FR-00012"));
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].question_id, Some(id("Q-1")));
}

#[test]
fn wfst_fr_00199_answer_to_the_failed_acceptance_question_resets_its_failed_passes() {
    let mut plan = Plan::default();
    add_story(&mut plan, "Story-1");
    add_story(&mut plan, "Story-2");
    fail_acceptance(&mut plan, "Story-1", 3);
    fail_acceptance(&mut plan, "Story-2", 2);

    plan.record_answer(answer("Story-1", None, false)).unwrap();
    assert_eq!(failed_passes(&plan, "Story-1"), 0);
    assert_eq!(
        failed_passes(&plan, "Story-2"),
        2,
        "other story keeps its count"
    );
}

/// A planner question about the story is not the failed acceptance question.
#[test]
fn wfst_fr_00199_answer_through_a_question_keeps_failed_passes() {
    let mut plan = Plan::default();
    add_story(&mut plan, "Story-1");
    fail_acceptance(&mut plan, "Story-1", 4);
    ask(&mut plan, "Q-1", "Story-1");
    plan.record_answer(answer("Story-1", Some("Q-1"), false))
        .unwrap();
    assert_eq!(failed_passes(&plan, "Story-1"), 4);
}

/// Below the limit the tool asks no failed acceptance question,
/// so a gate answer keeps the count.
#[test]
fn wfst_fr_00199_answer_below_the_limit_keeps_failed_passes() {
    let mut plan = Plan::default();
    add_story(&mut plan, "Story-1");
    fail_acceptance(&mut plan, "Story-1", 2);
    plan.record_answer(answer("Story-1", None, false)).unwrap();
    assert_eq!(failed_passes(&plan, "Story-1"), 2);
}

#[test]
fn wfst_fr_00199_answer_about_other_items_keeps_failed_passes() {
    let mut plan = Plan::default();
    add_story(&mut plan, "Story-1");
    plan.add_task(new_task("Task-1", "Story-1")).unwrap();
    approve_plan(&mut plan);
    for to in [TaskState::InProgress, TaskState::Verified, TaskState::Done] {
        plan.change_task_state(&id("Task-1"), to, None).unwrap();
    }
    fail_acceptance(&mut plan, "Story-1", 3);
    for key in ["Task-1", PLAN_KEY, "Req-1", "Story-10"] {
        plan.record_answer(answer(key, None, false)).unwrap();
        assert_eq!(failed_passes(&plan, "Story-1"), 3, "answer about {key}");
    }
}

/// The limit is reached at three passes, so a count above it resets too.
#[test]
fn wfst_fr_00199_answer_above_the_limit_resets_failed_passes() {
    let mut plan = Plan::default();
    add_story(&mut plan, "Story-1");
    fail_acceptance(&mut plan, "Story-1", 5);
    plan.record_answer(answer("Story-1", None, false)).unwrap();
    assert_eq!(failed_passes(&plan, "Story-1"), 0);
}

/// A defect decision keyed on the story, answered through its question,
/// leaves the failed acceptance question as the next work.
#[test]
fn wfst_fr_00199_failed_acceptance_question_stays_after_a_story_question_answer() {
    let mut plan = Plan::default();
    add_story(&mut plan, "Story-1");
    approve_plan(&mut plan);
    fail_acceptance(&mut plan, "Story-1", 3);
    ask(&mut plan, "Q-1", "Story-1");
    plan.record_answer(answer("Story-1", Some("Q-1"), false))
        .unwrap();
    assert_eq!(
        plan.next_work(),
        NextWork::FailedAcceptance {
            story: id("Story-1"),
            failed_passes: 3,
        }
    );
    plan.record_answer(answer("Story-1", None, false)).unwrap();
    assert!(
        !matches!(plan.next_work(), NextWork::FailedAcceptance { .. }),
        "the answer to the failed acceptance question clears it"
    );
}

/// A refused answer about a story must not reset the count, WFST-AR-00013.
#[test]
fn wfst_fr_00199_refused_answer_keeps_failed_passes() {
    let mut plan = Plan::default();
    add_story(&mut plan, "Story-1");
    fail_acceptance(&mut plan, "Story-1", 3);
    assert_refused_unchanged(&mut plan, |plan| {
        plan.record_answer(answer("Story-1", Some("Q-9"), false))
    });
    assert_refused_unchanged(&mut plan, |plan| {
        plan.record_answer(answer("Story-1", None, true))
    });
    assert_eq!(failed_passes(&plan, "Story-1"), 3);
}

#[test]
fn wfst_fr_00120_stores_each_pending_question_with_every_field() {
    let mut plan = Plan::default();
    let new = NewQuestion {
        id: id("Q-7"),
        item_key: id("GEDT-STORY-00004"),
        text: id("Keep the <b>bold</b> option; or drop it?"),
        options: texts(&["keep", "drop", "defer to Inc-2"]),
        default: id("keep"),
    };
    plan.add_question(new.clone()).unwrap();
    assert_eq!(
        plan.questions(),
        [Question {
            id: new.id,
            item_key: new.item_key,
            text: new.text,
            options: new.options,
            default: new.default,
        }]
    );
}

#[test]
fn wfst_fr_00120_keeps_questions_in_the_order_they_were_added() {
    let mut plan = Plan::default();
    for (question, key) in [("Q-3", "Task-1"), ("Q-1", "Story-1"), ("Q-2", PLAN_KEY)] {
        ask(&mut plan, question, key);
    }
    assert_eq!(question_ids(&plan), ["Q-3", "Q-1", "Q-2"]);
}

/// Several pending questions may settle the same item; only the question ID is unique.
#[test]
fn wfst_fr_00120_accepts_two_questions_about_the_same_item() {
    let mut plan = Plan::default();
    ask(&mut plan, "Q-1", "Task-1");
    ask(&mut plan, "Q-2", "Task-1");
    assert_eq!(question_ids(&plan), ["Q-1", "Q-2"]);
}

#[test]
fn wfst_fr_00121_refuses_question_id_of_a_pending_question() {
    let mut plan = Plan::default();
    ask(&mut plan, "Q-1", "Task-1");
    let refusal = assert_refused_unchanged(&mut plan, |plan| {
        plan.add_question(new_question("Q-1", "Task-2"))
    });
    assert_eq!(refusal, Refusal::DuplicateQuestion(id("Q-1")));
}

#[test]
fn wfst_fr_00121_refuses_question_id_of_a_recorded_answer() {
    let mut plan = Plan::default();
    ask(&mut plan, "Q-1", "Task-1");
    plan.record_answer(answer("Task-1", Some("Q-1"), false))
        .unwrap();
    assert!(plan.questions().is_empty());
    let refusal = assert_refused_unchanged(&mut plan, |plan| {
        plan.add_question(new_question("Q-1", "Task-1"))
    });
    assert_eq!(refusal, Refusal::DuplicateQuestion(id("Q-1")));
}

/// Question IDs compare exactly; a near miss is a new ID.
#[test]
fn wfst_fr_00121_accepts_question_id_that_differs_only_slightly() {
    let mut plan = Plan::default();
    ask(&mut plan, "Q-1", "Task-1");
    ask(&mut plan, "Q-10", "Task-1");
    ask(&mut plan, "q-1", "Task-1");
    assert_eq!(question_ids(&plan), ["Q-1", "Q-10", "q-1"]);
}

#[test]
fn wfst_fr_00122_answer_removes_only_the_named_question() {
    let mut plan = Plan::default();
    ask(&mut plan, "Q-1", "Task-1");
    ask(&mut plan, "Q-2", "Task-1");
    ask(&mut plan, "Q-3", "Task-2");
    plan.record_answer(answer("Task-1", Some("Q-2"), false))
        .unwrap();
    assert_eq!(question_ids(&plan), ["Q-1", "Q-3"]);
}

/// An answer that names no question ID removes no question,
/// even when a pending question has the same item key.
#[test]
fn wfst_fr_00122_answer_without_question_id_removes_nothing() {
    let mut plan = Plan::default();
    ask(&mut plan, "Q-1", "Task-1");
    plan.record_answer(answer("Task-1", None, false)).unwrap();
    assert_eq!(question_ids(&plan), ["Q-1"]);
}

#[test]
fn wfst_fr_00123_refuses_answer_naming_an_unknown_question() {
    let mut plan = Plan::default();
    ask(&mut plan, "Q-1", "Task-1");
    let refusal = assert_refused_unchanged(&mut plan, |plan| {
        plan.record_answer(answer("Task-1", Some("Q-2"), false))
    });
    assert_eq!(refusal, Refusal::UnknownQuestion(id("Q-2")));
}

#[test]
fn wfst_fr_00123_refuses_second_answer_to_an_answered_question() {
    let mut plan = Plan::default();
    ask(&mut plan, "Q-1", "Task-1");
    plan.record_answer(answer("Task-1", Some("Q-1"), false))
        .unwrap();
    let refusal = assert_refused_unchanged(&mut plan, |plan| {
        plan.record_answer(answer("Task-1", Some("Q-1"), false))
    });
    assert_eq!(refusal, Refusal::UnknownQuestion(id("Q-1")));
    assert_eq!(plan.answers().len(), 1);
}

#[test]
fn wfst_fr_00124_refuses_answer_whose_item_key_differs_from_its_question() {
    let mut plan = Plan::default();
    ask(&mut plan, "Q-1", "Task-1");
    let refusal = assert_refused_unchanged(&mut plan, |plan| {
        plan.record_answer(answer("Task-2", Some("Q-1"), false))
    });
    assert_eq!(
        refusal,
        Refusal::ItemKeyMismatch {
            question: id("Q-1"),
            expected: id("Task-1"),
            actual: id("Task-2"),
        }
    );
    assert_eq!(question_ids(&plan), ["Q-1"], "question stays pending");
}

/// The plan approval through a pending question about another item is refused,
/// so an approval cannot settle the wrong question.
#[test]
fn wfst_fr_00124_refuses_plan_approval_naming_a_question_about_another_item() {
    let mut plan = Plan::default();
    ask(&mut plan, "Q-1", "Story-1");
    let refusal = assert_refused_unchanged(&mut plan, |plan| {
        plan.record_answer(answer(PLAN_KEY, Some("Q-1"), true))
    });
    assert!(matches!(refusal, Refusal::ItemKeyMismatch { .. }));
    assert!(!plan.is_approved());
}

#[test]
fn wfst_fr_00125_records_answer_verbatim_with_every_field() {
    let mut plan = Plan::default();
    ask(&mut plan, "Q-1", "GEDT-STORY-00004");
    let recorded = Answer {
        date: id("2026-11-29"),
        agent: id("tester"),
        question: id("Keep the <b>bold</b> option?  Yes; or `no`?"),
        answer: id("  Keep it, but 'only' in Inc-2 & later; $(not run)  "),
        item_key: id("GEDT-STORY-00004"),
        question_id: Some(id("Q-1")),
        approves_plan: false,
    };
    plan.record_answer(recorded.clone()).unwrap();
    assert_eq!(plan.answers(), std::slice::from_ref(&recorded));
}

#[test]
fn wfst_fr_00125_records_answer_without_question_id() {
    let mut plan = Plan::default();
    let recorded = answer("Task-1", None, false);
    plan.record_answer(recorded.clone()).unwrap();
    assert_eq!(plan.answers(), [recorded]);
    assert_eq!(plan.answers()[0].question_id, None);
}

#[test]
fn wfst_fr_00125_keeps_every_answer_in_recorded_order() {
    let mut plan = Plan::default();
    let keys = ["Task-1", "Story-1", "Task-1", PLAN_KEY];
    for key in keys {
        plan.record_answer(answer(key, None, false)).unwrap();
    }
    let recorded: Vec<&str> = plan.answers().iter().map(|a| a.item_key.as_str()).collect();
    assert_eq!(recorded, keys);
}

#[test]
fn wfst_fr_00126_plan_key_with_marker_records_the_approval() {
    let mut plan = Plan::default();
    assert!(!plan.is_approved());
    plan.record_answer(answer(PLAN_KEY, None, true)).unwrap();
    assert!(plan.is_approved());
    assert_ne!(plan.next_work(), NextWork::PlanApproval);
}

#[test]
fn wfst_fr_00126_approval_through_the_pending_plan_question() {
    let mut plan = Plan::default();
    ask(&mut plan, "Q-1", PLAN_KEY);
    plan.record_answer(answer(PLAN_KEY, Some("Q-1"), true))
        .unwrap();
    assert!(plan.is_approved());
    assert!(plan.questions().is_empty());
}

/// Without the marker, an answer about the plan is a rejection or a remark,
/// whatever its text says.
#[test]
fn wfst_fr_00126_plan_key_without_marker_records_no_approval() {
    let mut plan = Plan::default();
    let mut approving_text = answer(PLAN_KEY, None, false);
    approving_text.answer = id("approve");
    plan.record_answer(approving_text).unwrap();
    assert!(!plan.is_approved());
    assert_eq!(plan.next_work(), NextWork::PlanApproval);
    assert_eq!(plan.answers().len(), 1, "the answer is still recorded");
}

#[test]
fn wfst_fr_00127_refuses_marker_with_any_item_key_other_than_plan() {
    let mut plan = Plan::default();
    add_story(&mut plan, "Story-1");
    plan.add_task(new_task("Task-1", "Story-1")).unwrap();
    for key in [
        "Story-1", "Task-1", "Req-1", "Plan", "PLAN", "plans", "plan-1",
    ] {
        let refusal = assert_refused_unchanged(&mut plan, |plan| {
            plan.record_answer(answer(key, None, true))
        });
        assert_eq!(refusal, Refusal::ApprovalMarkerNotPlan(id(key)), "{key}");
    }
    assert!(!plan.is_approved());
    assert!(plan.answers().is_empty());
}

#[test]
fn wfst_fr_00127_refused_marker_keeps_the_named_question_pending() {
    let mut plan = Plan::default();
    ask(&mut plan, "Q-1", "Story-1");
    assert_refused_unchanged(&mut plan, |plan| {
        plan.record_answer(answer("Story-1", Some("Q-1"), true))
    });
    assert_eq!(question_ids(&plan), ["Q-1"]);
}

#[test]
fn wfst_fr_00128_refuses_story_id_plan() {
    let mut plan = Plan::default();
    let refusal = assert_refused_unchanged(&mut plan, |plan| {
        plan.add_story(NewStory {
            id: id(PLAN_KEY),
            increment: id("MVP"),
            depends_on: Vec::new(),
        })
    });
    assert!(matches!(refusal, Refusal::ReservedId { .. }), "{refusal:?}");
    assert!(
        plan.increment_order().is_empty(),
        "refused story named no increment"
    );
}

#[test]
fn wfst_fr_00128_refuses_task_id_plan() {
    let mut plan = Plan::default();
    add_story(&mut plan, "Story-1");
    let refusal = assert_refused_unchanged(&mut plan, |plan| {
        plan.add_task(new_task(PLAN_KEY, "Story-1"))
    });
    assert!(matches!(refusal, Refusal::ReservedId { .. }), "{refusal:?}");
}

#[test]
fn wfst_fr_00128_refuses_requirement_id_plan_in_every_status() {
    let mut plan = Plan::default();
    for status in RequirementStatus::ALL {
        let refusal = assert_refused_unchanged(&mut plan, |plan| {
            plan.set_requirement_status(id(PLAN_KEY), status, None)
        });
        assert!(
            matches!(refusal, Refusal::ReservedId { .. }),
            "{status}: {refusal:?}"
        );
    }
}

/// Only the exact value `plan` is reserved; neighbors of it are ordinary IDs.
#[test]
fn wfst_fr_00128_accepts_ids_that_only_contain_plan() {
    let mut plan = Plan::default();
    // Story, task, and requirement IDs are different IDs,
    // so each kind gets its own value.
    for prefix in ["plans", "plan-1", "plan.x", "xplan"] {
        let story = format!("{prefix}-STORY-1");
        let task = format!("{prefix}-Task-1");
        let requirement = format!("{prefix}-FR-1");
        plan.add_story(NewStory {
            id: id(&story),
            increment: id("MVP"),
            depends_on: Vec::new(),
        })
        .unwrap();
        plan.add_task(new_task(&task, &story)).unwrap();
        plan.set_requirement_status(id(&requirement), RequirementStatus::Draft, None)
            .unwrap();
        plan.set_requirement_status(id(&requirement), RequirementStatus::Approved, None)
            .unwrap();
    }
}

/// The reserved check covers the stored ID only; the refusal message names the kind.
#[test]
fn wfst_fr_00128_refusal_message_names_the_kind_and_value() {
    let mut plan = Plan::default();
    add_story(&mut plan, "Story-1");
    let message = plan
        .add_task(new_task(PLAN_KEY, "Story-1"))
        .unwrap_err()
        .to_string();
    assert!(message.contains("task ID"), "{message}");
    assert!(message.contains("plan"), "{message}");
}

type Operation = Box<dyn FnOnce(&mut Plan)>;

/// Every later operation, accepted or refused, keeps the recorded plan approval.
#[test]
fn wfst_fr_00129_plan_approval_survives_every_later_operation() {
    let mut plan = Plan::default();
    approve_plan(&mut plan);
    let mut checks: Vec<(&str, Operation)> = Vec::new();
    checks.push((
        "requirement",
        Box::new(|p| {
            p.set_requirement_status(id("Req-1"), RequirementStatus::Draft, None)
                .unwrap();
            p.set_requirement_status(id("Req-1"), RequirementStatus::Approved, None)
                .unwrap()
        }),
    ));
    checks.push(("story", Box::new(|p| add_story(p, "Story-1"))));
    checks.push(("story 2", Box::new(|p| add_story(p, "Story-2"))));
    checks.push((
        "task",
        Box::new(|p| p.add_task(new_task("Task-1", "Story-1")).unwrap()),
    ));
    checks.push((
        "task states",
        Box::new(|p| {
            for to in [TaskState::InProgress, TaskState::Verified, TaskState::Done] {
                p.change_task_state(&id("Task-1"), to, None).unwrap();
            }
        }),
    ));
    checks.push((
        "failed acceptance",
        Box::new(|p| {
            p.record_acceptance(&id("Story-1"), AcceptanceResult::Failed, Vec::new())
                .unwrap()
        }),
    ));
    checks.push((
        "passed acceptance",
        Box::new(|p| {
            p.record_acceptance(&id("Story-1"), AcceptanceResult::Passed, Vec::new())
                .unwrap()
        }),
    ));
    checks.push((
        "reopen",
        Box::new(|p| {
            p.reopen_acceptance(&id("Story-1"), vec![id("Req-1")])
                .unwrap()
        }),
    ));
    checks.push((
        "defer",
        Box::new(|p| p.defer_story(&id("Story-2")).unwrap()),
    ));
    checks.push((
        "bring back",
        Box::new(|p| p.bring_back_story(&id("Story-2"), id("Inc-2")).unwrap()),
    ));
    checks.push((
        "retire",
        Box::new(|p| p.retire_story(&id("Story-2")).unwrap()),
    ));
    checks.push(("question", Box::new(|p| ask(p, "Q-1", PLAN_KEY))));
    checks.push((
        "rejection",
        Box::new(|p| {
            let mut reject = answer(PLAN_KEY, Some("Q-1"), false);
            reject.answer = id("reject");
            p.record_answer(reject).unwrap();
        }),
    ));
    checks.push((
        "refused answer",
        Box::new(|p| {
            p.record_answer(answer("Story-1", None, true)).unwrap_err();
        }),
    ));
    checks.push((
        "refused task",
        Box::new(|p| {
            p.add_task(new_task(PLAN_KEY, "Story-1")).unwrap_err();
        }),
    ));
    for (name, operation) in checks {
        operation(&mut plan);
        assert!(plan.is_approved(), "approval lost after {name}");
    }
    assert_eq!(
        plan.story(&id("Story-2")).unwrap().placement,
        StoryPlacement::Retired
    );
    assert_ne!(plan.next_work(), NextWork::PlanApproval);
}

/// Pending question and answer identifiers are validated like every other identifier,
/// so hostile values never reach the plan, WFST-AR-00031 and WFST-AR-00033.
#[test]
fn wfst_fr_00120_question_id_and_item_key_refuse_hostile_values() {
    for value in [
        "Q-1; rm -rf ~",
        "$(id)",
        "../../etc/passwd",
        "' OR '1'='1",
        "<script>alert(1)</script>",
        "plan\n",
        "",
    ] {
        assert!(value.parse::<QuestionId>().is_err(), "question {value:?}");
        assert!(value.parse::<ItemKey>().is_err(), "item key {value:?}");
    }
}

fn story_named(plan: &mut Plan, story_id: &str) -> Result<(), Refusal> {
    plan.add_story(NewStory {
        id: id(story_id),
        increment: id("MVP"),
        depends_on: Vec::new(),
    })
}

fn task_named(plan: &mut Plan, task_id: &str) -> Result<(), Refusal> {
    plan.add_task(NewTask {
        id: id(task_id),
        story: id("Story-1"),
        kind: TaskKind::Story,
        increment: id("MVP"),
        depends_on: Vec::new(),
        definition_of_done: vec![id("Criterion-1")],
        covers: Vec::new(),
    })
}

fn requirement_named(plan: &mut Plan, requirement_id: &str) -> Result<(), Refusal> {
    plan.set_requirement_status(id(requirement_id), RequirementStatus::Draft, None)
}

/// Plan with story Story-1, task Task-1, and requirement Req-1.
fn one_of_each_kind() -> Plan {
    let mut plan = Plan::default();
    story_named(&mut plan, "Story-1").unwrap();
    task_named(&mut plan, "Task-1").unwrap();
    requirement_named(&mut plan, "Req-1").unwrap();
    plan
}

type NewItem = fn(&mut Plan, &str) -> Result<(), Refusal>;

/// Every pair of kinds: a new item of one kind reuses the ID of an item of another kind.
#[test]
fn wfst_fr_00200_refuses_id_of_an_item_of_another_kind() {
    let cases: [(&str, NewItem, &str); 6] = [
        ("story over task", story_named, "Task-1"),
        ("story over requirement", story_named, "Req-1"),
        ("task over story", task_named, "Story-1"),
        ("task over requirement", task_named, "Req-1"),
        ("requirement over story", requirement_named, "Story-1"),
        ("requirement over task", requirement_named, "Task-1"),
    ];
    for (case, add, existing) in cases {
        let mut plan = one_of_each_kind();
        let refusal = assert_refused_unchanged(&mut plan, |plan| add(plan, existing));
        assert!(
            matches!(refusal, Refusal::IdUsedByOtherKind { .. }),
            "{case}: {refusal:?}"
        );
    }
}

/// IDs that differ only in case are different IDs.
#[test]
fn wfst_fr_00200_ids_differing_in_case_are_distinct() {
    let mut plan = one_of_each_kind();
    story_named(&mut plan, "task-1").unwrap();
    task_named(&mut plan, "req-1").unwrap();
    requirement_named(&mut plan, "story-1").unwrap();
}

#[test]
fn wfst_fr_00201_refusal_names_kind_and_id_of_existing_item() {
    for (add, existing, kind) in [
        (story_named as NewItem, "Task-1", "task"),
        (task_named, "Req-1", "requirement"),
        (requirement_named, "Story-1", "story"),
    ] {
        let message = add(&mut one_of_each_kind(), existing)
            .unwrap_err()
            .to_string();
        assert!(
            message.contains(&format!("{existing} is already the ID of a {kind};")),
            "{message}"
        );
    }
}

#[test]
fn wfst_fr_00077_refuses_new_story_with_id_of_a_story() {
    let mut plan = one_of_each_kind();
    let refusal = assert_refused_unchanged(&mut plan, |plan| story_named(plan, "Story-1"));
    assert_eq!(refusal, Refusal::DuplicateStory(id("Story-1")));
}

#[test]
fn wfst_fr_00078_refuses_new_task_with_id_of_a_task() {
    let mut plan = one_of_each_kind();
    let refusal = assert_refused_unchanged(&mut plan, |plan| task_named(plan, "Task-1"));
    assert_eq!(refusal, Refusal::DuplicateTask(id("Task-1")));
}

#[test]
fn wfst_fr_00079_status_change_updates_the_existing_requirement() {
    let mut plan = one_of_each_kind();
    plan.set_requirement_status(id("Req-1"), RequirementStatus::Approved, None)
        .unwrap();
    assert_eq!(plan.requirements().len(), 1);
    assert_eq!(
        plan.requirement(&id("Req-1")).unwrap().status,
        RequirementStatus::Approved
    );
}

/// An answer of several lines comes back exactly as the product owner wrote it.
#[test]
fn wfst_ar_00037_multi_line_answer_is_recorded_verbatim() {
    let text = "Approve, with two notes:\n\n- keep Story-2 in MVP\n- defer Story-3";
    let mut plan = Plan::default();
    plan.record_answer(Answer {
        date: id("2026-11-29"),
        agent: id("orchestrator"),
        question: id("Approve the plan?"),
        answer: id(text),
        item_key: id(PLAN_KEY),
        question_id: None,
        approves_plan: true,
    })
    .unwrap();
    let answers = plan.answers_for(&id(PLAN_KEY));
    assert_eq!(answers.len(), 1);
    assert_eq!(answers[0].answer.as_str(), text);
}
