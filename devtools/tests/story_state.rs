//! Story state, increment state,
//! and story acceptance tests through the public library API.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`:
//! WFST-FR-00024 to WFST-FR-00029, the retired part of WFST-FR-00031,
//! WFST-FR-00032 to WFST-FR-00034, WFST-FR-00074, WFST-FR-00080 to WFST-FR-00094,
//! and the in-memory part of WFST-AR-00013.
//! Each test name starts with the requirement ID it verifies.

use std::fmt::Debug;
use std::str::FromStr;

use devtools::id::{IncrementId, Text};
use devtools::model::{
    Acceptance, AcceptanceResult, RequirementStatus, StoryPlacement, StoryState, TaskKind,
    TaskState,
};
use devtools::plan::{NewStory, NewTask, Plan};
use devtools::refusal::Refusal;

use TaskState::{Done, InProgress, Planned, Retired, Verified, Waiting};

fn id<T: FromStr>(value: &str) -> T
where
    T::Err: Debug,
{
    value.parse().unwrap()
}

fn add_story_in(plan: &mut Plan, story_id: &str, increment: &str) {
    plan.add_story(NewStory {
        id: id(story_id),
        increment: id(increment),
        depends_on: Vec::new(),
    })
    .unwrap();
}

fn add_story(plan: &mut Plan, story_id: &str) {
    add_story_in(plan, story_id, "MVP");
}

fn add_task(plan: &mut Plan, task_id: &str, story_id: &str) {
    plan.add_task(NewTask {
        id: id(task_id),
        story: id(story_id),
        kind: TaskKind::Story,
        increment: id("MVP"),
        depends_on: Vec::new(),
        definition_of_done: vec![id("Criterion-1")],
        covers: Vec::new(),
    })
    .unwrap();
}

/// Path of accepted changes from planned to each task state.
fn path_to(state: TaskState) -> &'static [TaskState] {
    match state {
        Planned => &[],
        InProgress => &[InProgress],
        Verified => &[InProgress, Verified],
        Done => &[InProgress, Verified, Done],
        Waiting => &[Waiting],
        Retired => &[Retired],
    }
}

fn move_task(plan: &mut Plan, task_id: &str, state: TaskState) {
    for &step in path_to(state) {
        let wait_reason = (step == Waiting).then(|| id::<Text>("synthetic wait"));
        plan.change_task_state(&id(task_id), step, wait_reason)
            .unwrap();
    }
}

/// Approved plan with story Story-1,
/// whose tasks Task-0, Task-1, and so on reach the given states.
fn story_with_tasks(states: &[TaskState]) -> Plan {
    let mut plan = Plan::default();
    add_story(&mut plan, "Story-1");
    for index in 0..states.len() {
        add_task(&mut plan, &format!("Task-{index}"), "Story-1");
    }
    approve_plan(&mut plan);
    for (index, state) in states.iter().enumerate() {
        move_task(&mut plan, &format!("Task-{index}"), *state);
    }
    plan
}

fn state(plan: &Plan, story_id: &str) -> StoryState {
    plan.story_state(&id(story_id)).unwrap()
}

/// Increment done for an increment that a story names.
fn increment_done_known(plan: &Plan, increment: &IncrementId) -> bool {
    plan.increment_done(increment)
        .expect("a story names the increment")
}

fn files(names: &[&str]) -> Vec<Text> {
    names.iter().map(|name| id(name)).collect()
}

fn accept(plan: &mut Plan, story_id: &str, result: AcceptanceResult) -> Result<(), Refusal> {
    plan.record_acceptance(&id(story_id), result, Vec::new())
}

/// Story Story-1 with one done task, accepted, so its state is done.
fn done_story() -> Plan {
    let mut plan = story_with_tasks(&[Done]);
    accept(&mut plan, "Story-1", AcceptanceResult::Passed).unwrap();
    plan
}

fn approved(plan: &mut Plan, requirement: &str) {
    plan.set_requirement_status(id(requirement), RequirementStatus::Draft, None)
        .unwrap();
    plan.set_requirement_status(id(requirement), RequirementStatus::Approved, None)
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

#[test]
fn wfst_fr_00024_refuses_new_task_for_retired_story() {
    let mut plan = story_with_tasks(&[Planned]);
    plan.retire_story(&id("Story-1")).unwrap();
    let refusal = assert_refused_unchanged(&mut plan, |plan| {
        plan.add_task(NewTask {
            id: id("Task-9"),
            story: id("Story-1"),
            kind: TaskKind::Cleanup,
            increment: id("MVP"),
            depends_on: Vec::new(),
            definition_of_done: vec![id("Criterion-1")],
            covers: Vec::new(),
        })
    });
    assert_eq!(
        refusal,
        Refusal::StoryNotActive {
            story: id("Story-1"),
            placement: StoryPlacement::Retired
        }
    );
}

#[test]
fn wfst_fr_00025_new_story_stores_every_field() {
    let mut plan = Plan::default();
    add_story(&mut plan, "Story-1");
    plan.add_story(NewStory {
        id: id("Story-2"),
        increment: id("Inc-2"),
        depends_on: vec![id("Story-1")],
    })
    .unwrap();
    let story = plan.story(&id("Story-2")).unwrap();
    assert_eq!(story.id, id("Story-2"));
    assert_eq!(story.increment, Some(id("Inc-2")));
    assert_eq!(story.depends_on, vec![id("Story-1")]);
    assert_eq!(story.acceptance, Acceptance::Pending);
    assert_eq!(story.failed_acceptance_passes, 0);
    assert!(story.recheck_requirements.is_empty());
    assert!(story.waivers.is_empty());
    assert!(story.acceptance_test_files.is_empty());
}

#[test]
fn wfst_fr_00025_acceptance_fields_hold_recorded_values() {
    let mut plan = story_with_tasks(&[Done]);
    approved(&mut plan, "Req-1");
    plan.reopen_acceptance(&id("Story-1"), vec![id("Req-1")])
        .unwrap();
    plan.record_acceptance(
        &id("Story-1"),
        AcceptanceResult::Failed,
        files(&["tests/a.rs"]),
    )
    .unwrap();
    let story = plan.story(&id("Story-1")).unwrap();
    assert_eq!(story.failed_acceptance_passes, 1);
    assert_eq!(story.recheck_requirements, vec![id("Req-1")]);
    assert_eq!(story.acceptance_test_files, files(&["tests/a.rs"]));
}

#[test]
fn wfst_fr_00026_retired_wins_over_every_other_match() {
    for tasks in [vec![], vec![Done], vec![Done, Planned]] {
        let mut plan = story_with_tasks(&tasks);
        if tasks == [Done] {
            accept(&mut plan, "Story-1", AcceptanceResult::Passed).unwrap();
        }
        plan.retire_story(&id("Story-1")).unwrap();
        assert_eq!(state(&plan, "Story-1"), StoryState::Retired, "{tasks:?}");
    }
    let mut plan = story_with_tasks(&[]);
    plan.defer_story(&id("Story-1")).unwrap();
    plan.retire_story(&id("Story-1")).unwrap();
    assert_eq!(
        state(&plan, "Story-1"),
        StoryState::Retired,
        "deferred, then retired"
    );
}

#[test]
fn wfst_fr_00026_deferred_wins_over_done_and_ready() {
    let mut plan = done_story();
    plan.defer_story(&id("Story-1")).unwrap();
    assert_eq!(
        state(&plan, "Story-1"),
        StoryState::Deferred,
        "done task, passed"
    );

    let mut plan = story_with_tasks(&[]);
    plan.defer_story(&id("Story-1")).unwrap();
    assert_eq!(state(&plan, "Story-1"), StoryState::Deferred, "no tasks");
}

#[test]
fn wfst_fr_00026_done_and_ready_follow_the_story_acceptance() {
    let mut plan = story_with_tasks(&[Done, Done, Retired]);
    assert_eq!(state(&plan, "Story-1"), StoryState::ReadyForAcceptance);
    accept(&mut plan, "Story-1", AcceptanceResult::Passed).unwrap();
    assert_eq!(state(&plan, "Story-1"), StoryState::Done);
}

#[test]
fn wfst_fr_00026_waiting_when_every_task_not_done_is_waiting() {
    for tasks in [
        vec![Waiting],
        vec![Waiting, Waiting],
        vec![Done, Waiting],
        vec![Waiting, Retired, Done],
    ] {
        let plan = story_with_tasks(&tasks);
        assert_eq!(state(&plan, "Story-1"), StoryState::Waiting, "{tasks:?}");
    }
}

#[test]
fn wfst_fr_00026_planned_when_every_task_is_planned() {
    for tasks in [
        vec![Planned],
        vec![Planned, Planned],
        vec![Planned, Retired],
    ] {
        let plan = story_with_tasks(&tasks);
        assert_eq!(state(&plan, "Story-1"), StoryState::Planned, "{tasks:?}");
    }
}

#[test]
fn wfst_fr_00026_in_progress_for_every_other_combination() {
    for tasks in [
        vec![InProgress],
        vec![Verified],
        vec![Planned, Done],
        vec![Planned, Waiting],
        vec![Waiting, InProgress],
        vec![Done, Verified],
        vec![Planned, InProgress, Retired],
    ] {
        let plan = story_with_tasks(&tasks);
        assert_eq!(state(&plan, "Story-1"), StoryState::InProgress, "{tasks:?}");
    }
}

#[test]
fn wfst_fr_00026_unknown_story_has_no_state() {
    let plan = story_with_tasks(&[]);
    assert_eq!(plan.story_state(&id("Story-9")), None);
}

/// Every task planned and every task done both hold for a story without tasks;
/// the earlier match, ready for acceptance, wins.
#[test]
fn wfst_fr_00027_story_without_tasks_counts_as_every_task_done() {
    let mut plan = story_with_tasks(&[]);
    assert_eq!(state(&plan, "Story-1"), StoryState::ReadyForAcceptance);
    accept(&mut plan, "Story-1", AcceptanceResult::Passed).unwrap();
    assert_eq!(state(&plan, "Story-1"), StoryState::Done);
}

#[test]
fn wfst_fr_00027_story_with_only_retired_tasks_counts_as_every_task_done() {
    let plan = story_with_tasks(&[Retired, Retired]);
    assert_eq!(state(&plan, "Story-1"), StoryState::ReadyForAcceptance);
}

#[test]
fn wfst_fr_00028_passed_acceptance_resets_failures_and_rechecks() {
    let mut plan = story_with_tasks(&[Done]);
    approved(&mut plan, "Req-1");
    approved(&mut plan, "Req-2");
    plan.reopen_acceptance(&id("Story-1"), vec![id("Req-1"), id("Req-2")])
        .unwrap();
    accept(&mut plan, "Story-1", AcceptanceResult::Failed).unwrap();
    accept(&mut plan, "Story-1", AcceptanceResult::Failed).unwrap();
    assert_eq!(
        plan.story(&id("Story-1")).unwrap().failed_acceptance_passes,
        2
    );

    accept(&mut plan, "Story-1", AcceptanceResult::Passed).unwrap();
    let story = plan.story(&id("Story-1")).unwrap();
    assert_eq!(story.failed_acceptance_passes, 0);
    assert!(story.recheck_requirements.is_empty());
}

#[test]
fn wfst_fr_00029_failed_acceptance_adds_one_per_pass() {
    let mut plan = story_with_tasks(&[Done]);
    for expected in 1..=3 {
        accept(&mut plan, "Story-1", AcceptanceResult::Failed).unwrap();
        assert_eq!(
            plan.story(&id("Story-1")).unwrap().failed_acceptance_passes,
            expected
        );
    }
}

#[test]
fn wfst_fr_00031_refuses_deferring_a_retired_story() {
    let mut plan = story_with_tasks(&[Planned]);
    plan.retire_story(&id("Story-1")).unwrap();
    let refusal = assert_refused_unchanged(&mut plan, |plan| plan.defer_story(&id("Story-1")));
    assert_eq!(
        refusal,
        Refusal::StoryNotActive {
            story: id("Story-1"),
            placement: StoryPlacement::Retired
        }
    );
}

#[test]
fn wfst_fr_00032_increment_done_when_every_story_is_done_or_retired() {
    let mut plan = done_story();
    add_story(&mut plan, "Story-2");
    add_task(&mut plan, "Task-9", "Story-2");
    add_story_in(&mut plan, "Story-3", "Inc-2");
    let mvp: IncrementId = id("MVP");
    assert!(!increment_done_known(&plan, &mvp), "Story-2 is planned");

    plan.retire_story(&id("Story-2")).unwrap();
    assert!(increment_done_known(&plan, &mvp));
    assert!(
        !increment_done_known(&plan, &id("Inc-2")),
        "Story-3 is ready for acceptance"
    );
}

#[test]
fn wfst_fr_00032_ready_or_waiting_story_keeps_increment_open() {
    let plan = story_with_tasks(&[Done]);
    assert!(
        !increment_done_known(&plan, &id("MVP")),
        "ready for acceptance"
    );
    let plan = story_with_tasks(&[Done, Waiting]);
    assert!(!increment_done_known(&plan, &id("MVP")), "waiting");
}

/// A deferred story belongs to no increment, WFST-FR-00085, so it does not keep one open.
#[test]
fn wfst_fr_00032_deferred_story_does_not_keep_its_former_increment_open() {
    let mut plan = done_story();
    add_story(&mut plan, "Story-2");
    plan.defer_story(&id("Story-2")).unwrap();
    assert!(increment_done_known(&plan, &id("MVP")));
    assert_eq!(plan.increments(), vec![id::<IncrementId>("MVP")]);
}

/// An increment exists only while a story names it,
/// so the tool has no answer for an increment that no story names.
#[test]
fn wfst_fr_00032_increment_that_no_story_names_has_no_done_state() {
    let mut plan = done_story();
    assert_eq!(plan.increment_done(&id("Inc-9")), None);

    add_story_in(&mut plan, "Story-2", "Inc-2");
    plan.defer_story(&id("Story-2")).unwrap();
    assert_eq!(
        plan.increment_done(&id("Inc-2")),
        None,
        "deferral emptied Inc-2"
    );
}

#[test]
fn wfst_fr_00033_retires_a_story_from_every_other_state() {
    let mut cases: Vec<(StoryState, Plan)> = vec![
        (StoryState::Planned, story_with_tasks(&[Planned])),
        (StoryState::InProgress, story_with_tasks(&[InProgress])),
        (StoryState::Waiting, story_with_tasks(&[Waiting])),
        (StoryState::ReadyForAcceptance, story_with_tasks(&[Done])),
        (StoryState::Done, done_story()),
    ];
    let mut deferred = story_with_tasks(&[]);
    deferred.defer_story(&id("Story-1")).unwrap();
    cases.push((StoryState::Deferred, deferred));
    for (from, mut plan) in cases {
        assert_eq!(state(&plan, "Story-1"), from);
        plan.retire_story(&id("Story-1")).unwrap();
        assert_eq!(
            plan.story(&id("Story-1")).unwrap().placement,
            StoryPlacement::Retired,
            "from {from}"
        );
        assert_eq!(state(&plan, "Story-1"), StoryState::Retired, "from {from}");
    }
}

#[test]
fn wfst_fr_00034_retiring_a_story_retires_every_task_that_is_not_done() {
    let states = [Planned, InProgress, Verified, Waiting, Done, Retired];
    let mut plan = story_with_tasks(&states);
    add_story(&mut plan, "Story-2");
    add_task(&mut plan, "Task-other", "Story-2");

    plan.retire_story(&id("Story-1")).unwrap();

    for (index, before) in states.iter().enumerate() {
        let task = plan.task(&id(&format!("Task-{index}"))).unwrap();
        let expected = if *before == Done { Done } else { Retired };
        assert_eq!(task.state, expected, "task in {before}");
        assert_eq!(task.wait_reason, None, "task in {before}");
    }
    assert_eq!(plan.task(&id("Task-other")).unwrap().state, Planned);
}

#[test]
fn wfst_fr_00074_refuses_repeated_recheck_requirement() {
    let mut plan = done_story();
    approved(&mut plan, "Req-1");
    approved(&mut plan, "Req-2");
    for recheck in [vec!["Req-1", "Req-1"], vec!["Req-1", "Req-2", "Req-1"]] {
        let refusal = assert_refused_unchanged(&mut plan, |plan| {
            plan.reopen_acceptance(&id("Story-1"), recheck.iter().map(|req| id(req)).collect())
        });
        assert_eq!(
            refusal,
            Refusal::DuplicateEntry {
                item: "Story-1".to_owned(),
                list: "re-check requirements",
                value: "Req-1".to_owned()
            }
        );
    }
}

#[test]
fn wfst_fr_00080_refuses_retiring_a_retired_story() {
    let mut plan = story_with_tasks(&[Planned]);
    plan.retire_story(&id("Story-1")).unwrap();
    let refusal = assert_refused_unchanged(&mut plan, |plan| plan.retire_story(&id("Story-1")));
    assert_eq!(refusal, Refusal::StoryAlreadyRetired(id("Story-1")));
    let refusal = assert_refused_unchanged(&mut plan, |plan| plan.retire_story(&id("Story-9")));
    assert_eq!(refusal, Refusal::UnknownStory(id("Story-9")));
}

#[test]
fn wfst_fr_00081_new_task_sets_acceptance_to_pending() {
    let mut plan = done_story();
    add_story(&mut plan, "Story-2");
    plan.record_acceptance(&id("Story-2"), AcceptanceResult::Passed, Vec::new())
        .unwrap();
    add_task(&mut plan, "Task-9", "Story-1");
    assert_eq!(
        plan.story(&id("Story-1")).unwrap().acceptance,
        Acceptance::Pending
    );
    assert_eq!(state(&plan, "Story-1"), StoryState::InProgress);
    assert_eq!(
        plan.story(&id("Story-2")).unwrap().acceptance,
        Acceptance::Passed
    );
}

#[test]
fn wfst_fr_00081_refused_task_keeps_acceptance() {
    let mut plan = done_story();
    let refusal = assert_refused_unchanged(&mut plan, |plan| {
        plan.add_task(NewTask {
            id: id("Task-9"),
            story: id("Story-1"),
            kind: TaskKind::Rework,
            increment: id("MVP"),
            depends_on: vec![id("Task-404")],
            definition_of_done: vec![id("Criterion-1")],
            covers: Vec::new(),
        })
    });
    assert!(matches!(refusal, Refusal::UnknownTaskDependency { .. }));
    assert_eq!(
        plan.story(&id("Story-1")).unwrap().acceptance,
        Acceptance::Passed
    );
}

#[test]
fn wfst_fr_00082_planner_sets_acceptance_back_to_pending() {
    let mut plan = done_story();
    plan.reopen_acceptance(&id("Story-1"), Vec::new()).unwrap();
    assert_eq!(
        plan.story(&id("Story-1")).unwrap().acceptance,
        Acceptance::Pending
    );
    assert_eq!(state(&plan, "Story-1"), StoryState::ReadyForAcceptance);
}

#[test]
fn wfst_fr_00083_reopening_replaces_recheck_requirements() {
    let mut plan = done_story();
    for req in ["Req-1", "Req-2", "Req-3"] {
        approved(&mut plan, req);
    }
    plan.reopen_acceptance(&id("Story-1"), vec![id("Req-1"), id("Req-2")])
        .unwrap();
    plan.reopen_acceptance(&id("Story-1"), vec![id("Req-3")])
        .unwrap();
    assert_eq!(
        plan.story(&id("Story-1")).unwrap().recheck_requirements,
        vec![id("Req-3")]
    );
    plan.reopen_acceptance(&id("Story-1"), Vec::new()).unwrap();
    assert!(
        plan.story(&id("Story-1"))
            .unwrap()
            .recheck_requirements
            .is_empty()
    );
}

#[test]
fn wfst_fr_00084_refuses_acceptance_result_unless_ready_for_acceptance() {
    let mut not_ready: Vec<(StoryState, Plan)> = vec![
        (StoryState::Planned, story_with_tasks(&[Planned])),
        (StoryState::InProgress, story_with_tasks(&[Verified])),
        (StoryState::Waiting, story_with_tasks(&[Waiting])),
        (StoryState::Done, done_story()),
    ];
    let mut deferred = story_with_tasks(&[]);
    deferred.defer_story(&id("Story-1")).unwrap();
    not_ready.push((StoryState::Deferred, deferred));
    let mut retired = story_with_tasks(&[Done]);
    retired.retire_story(&id("Story-1")).unwrap();
    not_ready.push((StoryState::Retired, retired));

    for (story_state, mut plan) in not_ready {
        for result in [AcceptanceResult::Passed, AcceptanceResult::Failed] {
            let refusal = assert_refused_unchanged(&mut plan, |plan| {
                plan.record_acceptance(&id("Story-1"), result, files(&["tests/a.rs"]))
            });
            assert_eq!(
                refusal,
                Refusal::StoryNotReadyForAcceptance {
                    story: id("Story-1"),
                    state: story_state
                },
                "{story_state}, {result:?}"
            );
        }
    }
    let mut plan = story_with_tasks(&[]);
    let refusal = assert_refused_unchanged(&mut plan, |plan| {
        accept(plan, "Story-9", AcceptanceResult::Passed)
    });
    assert_eq!(refusal, Refusal::UnknownStory(id("Story-9")));
}

#[test]
fn wfst_fr_00085_deferring_clears_the_increment() {
    let mut plan = story_with_tasks(&[Planned]);
    plan.defer_story(&id("Story-1")).unwrap();
    assert_eq!(plan.story(&id("Story-1")).unwrap().increment, None);
    assert!(plan.increments().is_empty());
}

/// The bring back operation takes an increment that is not optional,
/// so bringing back a story without an increment cannot be expressed;
/// the command line part of WFST-FR-00086 is out of scope of the library.
#[test]
fn wfst_fr_00087_bringing_back_sets_the_named_increment() {
    let mut plan = story_with_tasks(&[]);
    plan.defer_story(&id("Story-1")).unwrap();
    plan.bring_back_story(&id("Story-1"), id("Inc-3")).unwrap();
    let story = plan.story(&id("Story-1")).unwrap();
    assert_eq!(story.increment, Some(id("Inc-3")));
    assert_eq!(story.placement, StoryPlacement::Active);
    assert_eq!(plan.increments(), vec![id::<IncrementId>("Inc-3")]);
}

#[test]
fn wfst_fr_00088_bringing_back_sets_acceptance_to_pending() {
    let mut plan = done_story();
    plan.defer_story(&id("Story-1")).unwrap();
    assert_eq!(
        plan.story(&id("Story-1")).unwrap().acceptance,
        Acceptance::Passed
    );
    plan.bring_back_story(&id("Story-1"), id("MVP")).unwrap();
    assert_eq!(
        plan.story(&id("Story-1")).unwrap().acceptance,
        Acceptance::Pending
    );
    assert_eq!(state(&plan, "Story-1"), StoryState::ReadyForAcceptance);
}

#[test]
fn wfst_fr_00089_refuses_recheck_id_that_is_not_a_requirement() {
    let mut plan = done_story();
    approved(&mut plan, "Req-1");
    for (recheck, unknown) in [
        (vec!["Req-9"], "Req-9"),
        (vec!["Req-1", "Story-1"], "Story-1"),
        (vec!["req-1"], "req-1"),
    ] {
        let refusal = assert_refused_unchanged(&mut plan, |plan| {
            plan.reopen_acceptance(&id("Story-1"), recheck.iter().map(|req| id(req)).collect())
        });
        assert_eq!(refusal, Refusal::UnknownRequirement(id(unknown)));
    }
}

/// Every stored requirement is a requirement of the application, whatever its status.
#[test]
fn wfst_fr_00089_accepts_recheck_id_in_any_status() {
    let mut plan = done_story();
    approved(&mut plan, "Req-new");
    plan.set_requirement_status(id("Req-draft"), RequirementStatus::Draft, None)
        .unwrap();
    plan.set_requirement_status(id("Req-old"), RequirementStatus::Draft, None)
        .unwrap();
    plan.set_requirement_status(id("Req-old"), RequirementStatus::Approved, None)
        .unwrap();
    plan.set_requirement_status(
        id("Req-old"),
        RequirementStatus::Superseded,
        Some(id("Req-new")),
    )
    .unwrap();
    plan.reopen_acceptance(
        &id("Story-1"),
        vec![id("Req-draft"), id("Req-old"), id("Req-new")],
    )
    .unwrap();
}

#[test]
fn wfst_fr_00090_refuses_reopening_deferred_or_retired_story() {
    let mut deferred = done_story();
    deferred.defer_story(&id("Story-1")).unwrap();
    let mut retired = done_story();
    retired.retire_story(&id("Story-1")).unwrap();
    for (placement, mut plan) in [
        (StoryPlacement::Deferred, deferred),
        (StoryPlacement::Retired, retired),
    ] {
        let refusal = assert_refused_unchanged(&mut plan, |plan| {
            plan.reopen_acceptance(&id("Story-1"), Vec::new())
        });
        assert_eq!(
            refusal,
            Refusal::StoryNotActive {
                story: id("Story-1"),
                placement
            }
        );
    }
    let mut plan = done_story();
    let refusal = assert_refused_unchanged(&mut plan, |plan| {
        plan.reopen_acceptance(&id("Story-9"), Vec::new())
    });
    assert_eq!(refusal, Refusal::UnknownStory(id("Story-9")));
}

#[test]
fn wfst_fr_00091_refuses_bringing_back_a_story_that_is_not_deferred() {
    let mut retired = story_with_tasks(&[]);
    retired.retire_story(&id("Story-1")).unwrap();
    for (placement, mut plan) in [
        (StoryPlacement::Active, story_with_tasks(&[Planned])),
        (StoryPlacement::Active, done_story()),
        (StoryPlacement::Retired, retired),
    ] {
        let refusal = assert_refused_unchanged(&mut plan, |plan| {
            plan.bring_back_story(&id("Story-1"), id("MVP"))
        });
        assert_eq!(
            refusal,
            Refusal::StoryNotDeferred {
                story: id("Story-1"),
                placement
            }
        );
    }
    let mut plan = story_with_tasks(&[]);
    let refusal = assert_refused_unchanged(&mut plan, |plan| {
        plan.bring_back_story(&id("Story-9"), id("MVP"))
    });
    assert_eq!(refusal, Refusal::UnknownStory(id("Story-9")));
}

#[test]
fn wfst_fr_00092_acceptance_adds_each_new_test_file_once() {
    let mut plan = story_with_tasks(&[Done]);
    plan.record_acceptance(
        &id("Story-1"),
        AcceptanceResult::Failed,
        files(&["tests/a.rs", "tests/b.rs", "tests/a.rs"]),
    )
    .unwrap();
    plan.record_acceptance(
        &id("Story-1"),
        AcceptanceResult::Passed,
        files(&["tests/b.rs", "tests/c.rs"]),
    )
    .unwrap();
    assert_eq!(
        plan.story(&id("Story-1")).unwrap().acceptance_test_files,
        files(&["tests/a.rs", "tests/b.rs", "tests/c.rs"])
    );
}

#[test]
fn wfst_fr_00093_failed_acceptance_keeps_acceptance_pending() {
    let mut plan = story_with_tasks(&[Done]);
    accept(&mut plan, "Story-1", AcceptanceResult::Failed).unwrap();
    assert_eq!(
        plan.story(&id("Story-1")).unwrap().acceptance,
        Acceptance::Pending
    );
    assert_eq!(state(&plan, "Story-1"), StoryState::ReadyForAcceptance);
}

#[test]
fn wfst_fr_00094_passed_acceptance_sets_acceptance_to_passed() {
    let mut plan = story_with_tasks(&[Done]);
    accept(&mut plan, "Story-1", AcceptanceResult::Passed).unwrap();
    assert_eq!(
        plan.story(&id("Story-1")).unwrap().acceptance,
        Acceptance::Passed
    );
    assert_eq!(state(&plan, "Story-1"), StoryState::Done);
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
