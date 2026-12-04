//! Task state tests through the public library API.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`:
//! WFST-FR-00009, WFST-FR-00011 to WFST-FR-00023, WFST-FR-00031,
//! WFST-FR-00070, WFST-FR-00072, WFST-FR-00073, and the in-memory part of WFST-AR-00013.
//! Each test name starts with the requirement ID it verifies.

use std::fmt::Debug;
use std::str::FromStr;

use devtools::id::{CriterionId, Text};
use devtools::model::{StoryPlacement, Task, TaskKind, TaskState};
use devtools::plan::{NewStory, NewTask, Plan};
use devtools::refusal::Refusal;

use TaskState::{Done, InProgress, Planned, Retired, Verified, Waiting};

fn id<T: FromStr>(value: &str) -> T
where
    T::Err: Debug,
{
    value.parse().unwrap()
}

fn add_story(plan: &mut Plan, story_id: &str) {
    plan.add_story(NewStory {
        id: id(story_id),
        increment: id("MVP"),
        depends_on: Vec::new(),
    })
    .unwrap();
}

fn new_task(task_id: &str, story_id: &str, depends_on: &[&str]) -> NewTask {
    NewTask {
        id: id(task_id),
        story: id(story_id),
        kind: TaskKind::Story,
        increment: id("MVP"),
        depends_on: depends_on.iter().map(|dep| id(dep)).collect(),
        definition_of_done: vec![id("Criterion-1")],
        covers: Vec::new(),
    }
}

fn task<'a>(plan: &'a Plan, task_id: &str) -> &'a Task {
    plan.task(&id(task_id)).unwrap()
}

fn reason(text: &str) -> Option<Text> {
    Some(id(text))
}

/// Changes the state, passing a wait reason exactly when the target is waiting.
fn change(plan: &mut Plan, task_id: &str, to: TaskState) -> Result<(), Refusal> {
    let wait_reason = if to == Waiting {
        reason("synthetic wait")
    } else {
        None
    };
    plan.change_task_state(&id(task_id), to, wait_reason)
}

/// Approved plan with story Story-1 and one planned task Task-1 without dependencies.
fn approved_single_task_plan() -> Plan {
    let mut plan = Plan::default();
    add_story(&mut plan, "Story-1");
    plan.add_task(new_task("Task-1", "Story-1", &[])).unwrap();
    approve_plan(&mut plan);
    plan
}

/// Path of accepted changes from planned to each state.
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

fn assert_refused_unchanged(
    plan: &mut Plan,
    operation: impl FnOnce(&mut Plan) -> Result<(), Refusal>,
) -> Refusal {
    let before = plan.clone();
    let refusal = operation(plan).expect_err("operation must be refused");
    assert_eq!(*plan, before, "a refused operation changed the plan");
    refusal
}

/// The allowed changes, transcribed from the text of WFST-FR-00013.
fn allowed_by_requirement(from: TaskState, to: TaskState) -> bool {
    let listed = [
        (Planned, InProgress),
        (InProgress, Verified),
        (Verified, Done),
        (Verified, InProgress),
        (Planned, Waiting),
        (InProgress, Waiting),
        (Verified, Waiting),
        (Waiting, Planned),
        (InProgress, Planned),
        (Verified, Planned),
    ];
    listed.contains(&(from, to)) || (to == Retired && !matches!(from, Done | Retired))
}

#[test]
fn wfst_fr_00009_new_task_stores_every_field() {
    let mut plan = Plan::default();
    add_story(&mut plan, "Story-1");
    // Story Story-2 names increment Inc-2,
    // so task Task-2 of story Story-1 may name Inc-2, WFST-FR-00117.
    plan.add_story(NewStory {
        id: id("Story-2"),
        increment: id("Inc-2"),
        depends_on: Vec::new(),
    })
    .unwrap();
    plan.set_requirement_status(id("Req-1"), "draft".parse().unwrap(), None)
        .unwrap();
    plan.set_requirement_status(id("Req-1"), "approved".parse().unwrap(), None)
        .unwrap();
    plan.add_task(new_task("Task-1", "Story-1", &[])).unwrap();
    plan.add_task(NewTask {
        id: id("Task-2"),
        story: id("Story-1"),
        kind: TaskKind::Defect,
        increment: id("Inc-2"),
        depends_on: vec![id("Task-1")],
        definition_of_done: vec![id("Criterion-1"), id("FR-1.2")],
        covers: vec![id("Req-1")],
    })
    .unwrap();

    let stored = task(&plan, "Task-2");
    assert_eq!(stored.id, id("Task-2"));
    assert_eq!(stored.story, id("Story-1"));
    assert_eq!(stored.kind, TaskKind::Defect);
    assert_eq!(stored.increment, id("Inc-2"));
    assert_eq!(stored.depends_on, vec![id("Task-1")]);
    assert_eq!(
        stored.definition_of_done,
        vec![id::<CriterionId>("Criterion-1"), id("FR-1.2")]
    );
    assert_eq!(stored.covers, vec![id("Req-1")]);
    assert_eq!(stored.state, Planned);
    assert_eq!(stored.wait_reason, None);
    assert!(stored.changed_files.is_empty());
    assert!(stored.open_findings.is_empty());
}

#[test]
fn wfst_fr_00009_wait_reason_is_stored_verbatim() {
    let mut plan = approved_single_task_plan();
    let text = "Waiting for answer Q-3; see <decision> & 'log'";
    plan.change_task_state(&id("Task-1"), Waiting, reason(text))
        .unwrap();
    assert_eq!(
        task(&plan, "Task-1").wait_reason.as_ref().unwrap().as_str(),
        text
    );
}

#[test]
fn wfst_fr_00009_tasks_keep_plan_order() {
    let mut plan = Plan::default();
    add_story(&mut plan, "Story-1");
    for task_id in ["Task-3", "Task-1", "Task-2"] {
        plan.add_task(new_task(task_id, "Story-1", &[])).unwrap();
    }
    let order: Vec<&str> = plan.tasks().iter().map(|task| task.id.as_str()).collect();
    assert_eq!(order, ["Task-3", "Task-1", "Task-2"]);
}

#[test]
fn wfst_fr_00011_every_kind_is_stored_and_other_kinds_are_refused() {
    let mut plan = Plan::default();
    add_story(&mut plan, "Story-1");
    for (index, name) in ["story", "rework", "defect", "cleanup"].iter().enumerate() {
        let kind: TaskKind = name.parse().unwrap();
        let task_id = format!("Task-{index}");
        let mut new = new_task(&task_id, "Story-1", &[]);
        new.kind = kind;
        plan.add_task(new).unwrap();
        assert_eq!(task(&plan, &task_id).kind.name(), *name);
    }
    for value in [
        "", "feature", "STORY", " story", "story ", "bug", "re-work", "cleanup;",
    ] {
        assert_eq!(
            value.parse::<TaskKind>(),
            Err(Refusal::UnknownTaskKind(value.to_owned())),
            "{value:?}"
        );
    }
}

#[test]
fn wfst_fr_00012_every_state_parses_and_other_states_are_refused() {
    for name in [
        "planned",
        "in-progress",
        "verified",
        "waiting",
        "done",
        "retired",
    ] {
        assert_eq!(name.parse::<TaskState>().unwrap().name(), name);
    }
    for value in [
        "",
        "Planned",
        "blocked",
        "deferred",
        "in_progress",
        "done\n",
        "ready",
    ] {
        assert_eq!(
            value.parse::<TaskState>(),
            Err(Refusal::UnknownTaskState(value.to_owned())),
            "{value:?}"
        );
    }
}

/// Reaches every from-state through the plan, then tries every to-state.
/// Guards are satisfied: the plan is approved, the task has no dependency,
/// and a wait reason is sent with each change to waiting.
#[test]
fn wfst_fr_00013_every_state_pair_through_the_plan_matches_the_requirement() {
    for from in TaskState::ALL {
        for to in TaskState::ALL {
            let mut plan = approved_single_task_plan();
            for &step in path_to(from) {
                change(&mut plan, "Task-1", step).unwrap();
            }
            assert_eq!(task(&plan, "Task-1").state, from);
            if allowed_by_requirement(from, to) {
                change(&mut plan, "Task-1", to)
                    .unwrap_or_else(|refusal| panic!("{from} -> {to} refused: {refusal}"));
                assert_eq!(task(&plan, "Task-1").state, to, "{from} -> {to}");
            } else {
                let refusal =
                    assert_refused_unchanged(&mut plan, |plan| change(plan, "Task-1", to));
                assert_eq!(
                    refusal,
                    Refusal::TransitionNotAllowed {
                        task: id("Task-1"),
                        from,
                        to
                    },
                    "{from} -> {to}"
                );
            }
        }
    }
}

#[test]
fn wfst_fr_00013_rework_loop_returns_to_verified_and_done() {
    let mut plan = approved_single_task_plan();
    for to in [
        InProgress, Verified, InProgress, Verified, Planned, InProgress, Verified, Done,
    ] {
        change(&mut plan, "Task-1", to).unwrap();
    }
    assert_eq!(task(&plan, "Task-1").state, Done);
}

#[test]
fn wfst_fr_00014_refuses_start_while_any_dependency_is_not_done() {
    for blocking in [Planned, InProgress, Verified, Waiting] {
        let mut plan = Plan::default();
        add_story(&mut plan, "Story-1");
        plan.add_task(new_task("Task-1", "Story-1", &[])).unwrap();
        plan.add_task(new_task("Task-2", "Story-1", &[])).unwrap();
        plan.add_task(new_task("Task-3", "Story-1", &["Task-1", "Task-2"]))
            .unwrap();
        approve_plan(&mut plan);
        for &step in path_to(Done) {
            change(&mut plan, "Task-1", step).unwrap();
        }
        for &step in path_to(blocking) {
            change(&mut plan, "Task-2", step).unwrap();
        }

        let refusal =
            assert_refused_unchanged(&mut plan, |plan| change(plan, "Task-3", InProgress));
        assert_eq!(
            refusal,
            Refusal::DependencyNotDone {
                task: id("Task-3"),
                dependency: id("Task-2"),
                state: blocking
            }
        );
    }
}

#[test]
fn wfst_fr_00014_starts_when_every_dependency_is_done() {
    let mut plan = Plan::default();
    add_story(&mut plan, "Story-1");
    plan.add_task(new_task("Task-1", "Story-1", &[])).unwrap();
    plan.add_task(new_task("Task-2", "Story-1", &[])).unwrap();
    plan.add_task(new_task("Task-3", "Story-1", &["Task-1", "Task-2"]))
        .unwrap();
    approve_plan(&mut plan);
    for task_id in ["Task-1", "Task-2"] {
        for &step in path_to(Done) {
            change(&mut plan, task_id, step).unwrap();
        }
    }
    change(&mut plan, "Task-3", InProgress).unwrap();
}

/// The dependency guard applies to the change from planned to in progress only.
#[test]
fn wfst_fr_00014_other_changes_ignore_unfinished_dependencies() {
    let mut plan = Plan::default();
    add_story(&mut plan, "Story-1");
    plan.add_task(new_task("Task-1", "Story-1", &[])).unwrap();
    plan.add_task(new_task("Task-2", "Story-1", &["Task-1"]))
        .unwrap();
    approve_plan(&mut plan);
    change(&mut plan, "Task-2", Waiting).unwrap();
    change(&mut plan, "Task-2", Planned).unwrap();
    change(&mut plan, "Task-2", Retired).unwrap();
}

#[test]
fn wfst_fr_00015_refuses_start_without_plan_approval_even_with_done_dependencies() {
    let mut plan = Plan::default();
    add_story(&mut plan, "Story-1");
    plan.add_task(new_task("Task-1", "Story-1", &[])).unwrap();
    assert!(!plan.is_approved());
    let refusal = assert_refused_unchanged(&mut plan, |plan| change(plan, "Task-1", InProgress));
    assert_eq!(refusal, Refusal::PlanNotApproved { task: id("Task-1") });

    approve_plan(&mut plan);
    assert!(plan.is_approved());
    change(&mut plan, "Task-1", InProgress).unwrap();
}

#[test]
fn wfst_fr_00016_refuses_waiting_without_reason_from_every_source_state() {
    for from in [Planned, InProgress, Verified] {
        let mut plan = approved_single_task_plan();
        for &step in path_to(from) {
            change(&mut plan, "Task-1", step).unwrap();
        }
        let refusal = assert_refused_unchanged(&mut plan, |plan| {
            plan.change_task_state(&id("Task-1"), Waiting, None)
        });
        assert_eq!(refusal, Refusal::WaitReasonMissing { task: id("Task-1") });

        plan.change_task_state(&id("Task-1"), Waiting, reason("decision Q-1"))
            .unwrap();
        assert_eq!(task(&plan, "Task-1").wait_reason, reason("decision Q-1"));
    }
}

/// A blank or control-character reason never reaches the plan: the text type refuses it.
#[test]
fn wfst_fr_00016_blank_reason_is_refused_at_the_boundary() {
    for value in ["", " ", "\t", "\n", "\u{a0}\u{2003}"] {
        assert!(value.parse::<Text>().is_err(), "{value:?}");
    }
}

#[test]
fn wfst_fr_00016_retiring_a_waiting_task_clears_its_reason() {
    let mut plan = approved_single_task_plan();
    change(&mut plan, "Task-1", Waiting).unwrap();
    change(&mut plan, "Task-1", Retired).unwrap();
    assert_eq!(task(&plan, "Task-1").wait_reason, None);
}

#[test]
fn wfst_fr_00017_refuses_dependency_that_is_not_a_task() {
    let mut plan = Plan::default();
    add_story(&mut plan, "Story-1");
    plan.add_task(new_task("Task-1", "Story-1", &[])).unwrap();
    for (task_id, depends_on, missing) in [
        ("Task-2", vec!["Task-9"], "Task-9"),
        ("Task-2", vec!["Story-1"], "Story-1"),
        ("Task-2", vec!["Task-2"], "Task-2"),
        ("Task-2", vec!["Task-1", "task-1"], "task-1"),
    ] {
        let refusal = assert_refused_unchanged(&mut plan, |plan| {
            plan.add_task(new_task(task_id, "Story-1", &depends_on))
        });
        assert_eq!(
            refusal,
            Refusal::UnknownTaskDependency {
                task: id(task_id),
                dependency: id(missing)
            }
        );
    }
    assert!(plan.task(&id("Task-2")).is_none());
}

#[test]
fn wfst_fr_00017_accepts_dependency_on_task_of_another_story() {
    let mut plan = Plan::default();
    add_story(&mut plan, "Story-1");
    add_story(&mut plan, "Story-2");
    plan.add_task(new_task("Task-1", "Story-1", &[])).unwrap();
    plan.add_task(new_task("Task-2", "Story-2", &["Task-1"]))
        .unwrap();
    assert_eq!(task(&plan, "Task-2").depends_on, vec![id("Task-1")]);
}

#[test]
fn wfst_fr_00018_retiring_removes_the_task_from_every_dependency_list() {
    let mut plan = Plan::default();
    add_story(&mut plan, "Story-1");
    add_story(&mut plan, "Story-2");
    plan.add_task(new_task("Task-1", "Story-1", &[])).unwrap();
    plan.add_task(new_task("Task-2", "Story-1", &[])).unwrap();
    plan.add_task(new_task("Task-3", "Story-1", &["Task-1", "Task-2"]))
        .unwrap();
    plan.add_task(new_task("Task-4", "Story-2", &["Task-2", "Task-1"]))
        .unwrap();
    approve_plan(&mut plan);
    for &step in path_to(Verified) {
        change(&mut plan, "Task-1", step).unwrap();
    }

    change(&mut plan, "Task-1", Retired).unwrap();

    assert_eq!(task(&plan, "Task-1").state, Retired);
    assert_eq!(task(&plan, "Task-3").depends_on, vec![id("Task-2")]);
    assert_eq!(task(&plan, "Task-4").depends_on, vec![id("Task-2")]);
    assert_eq!(
        task(&plan, "Task-2").depends_on,
        Vec::<devtools::id::TaskId>::new()
    );
}

#[test]
fn wfst_fr_00018_refused_retirement_keeps_dependencies() {
    let mut plan = approved_single_task_plan();
    plan.add_task(new_task("Task-2", "Story-1", &["Task-1"]))
        .unwrap();
    for &step in path_to(Done) {
        change(&mut plan, "Task-1", step).unwrap();
    }
    assert_refused_unchanged(&mut plan, |plan| change(plan, "Task-1", Retired));
    assert_eq!(task(&plan, "Task-2").depends_on, vec![id("Task-1")]);
}

#[test]
fn wfst_fr_00022_refuses_new_dependency_on_retired_task() {
    let mut plan = approved_single_task_plan();
    plan.add_task(new_task("Task-2", "Story-1", &[])).unwrap();
    change(&mut plan, "Task-1", Retired).unwrap();
    for depends_on in [vec!["Task-1"], vec!["Task-2", "Task-1"]] {
        let refusal = assert_refused_unchanged(&mut plan, |plan| {
            plan.add_task(new_task("Task-3", "Story-1", &depends_on))
        });
        assert_eq!(
            refusal,
            Refusal::RetiredDependency {
                task: id("Task-3"),
                dependency: id("Task-1")
            }
        );
    }
}

/// A task retired through a deferred story is a retired dependency as well.
#[test]
fn wfst_fr_00022_refuses_dependency_on_task_retired_by_deferral() {
    let mut plan = approved_single_task_plan();
    add_story(&mut plan, "Story-2");
    plan.add_task(new_task("Task-2", "Story-2", &[])).unwrap();
    plan.defer_story(&id("Story-2")).unwrap();
    let refusal = assert_refused_unchanged(&mut plan, |plan| {
        plan.add_task(new_task("Task-3", "Story-1", &["Task-2"]))
    });
    assert!(matches!(refusal, Refusal::RetiredDependency { .. }));
}

/// Every state other than retired is a valid dependency, done included.
#[test]
fn wfst_fr_00022_accepts_dependency_on_task_in_any_other_state() {
    for state in [Planned, InProgress, Verified, Waiting, Done] {
        let mut plan = approved_single_task_plan();
        for &step in path_to(state) {
            change(&mut plan, "Task-1", step).unwrap();
        }
        plan.add_task(new_task("Task-2", "Story-1", &["Task-1"]))
            .unwrap_or_else(|refusal| panic!("dependency in {state} refused: {refusal}"));
    }
}

#[test]
fn wfst_fr_00019_refuses_new_task_for_deferred_story_and_keeps_other_stories_open() {
    let mut plan = Plan::default();
    add_story(&mut plan, "Story-1");
    add_story(&mut plan, "Story-2");
    plan.defer_story(&id("Story-1")).unwrap();
    for kind in TaskKind::ALL {
        let mut new = new_task("Task-1", "Story-1", &[]);
        new.kind = kind;
        let refusal = assert_refused_unchanged(&mut plan, |plan| plan.add_task(new));
        assert!(matches!(refusal, Refusal::StoryNotActive { .. }), "{kind}");
    }
    plan.add_task(new_task("Task-1", "Story-2", &[])).unwrap();
}

#[test]
fn wfst_fr_00020_deferring_retires_every_task_that_is_not_done() {
    let mut plan = Plan::default();
    add_story(&mut plan, "Story-1");
    add_story(&mut plan, "Story-2");
    let states = [Planned, InProgress, Verified, Waiting, Done, Retired];
    for (index, _) in states.iter().enumerate() {
        plan.add_task(new_task(&format!("Task-{index}"), "Story-1", &[]))
            .unwrap();
    }
    plan.add_task(new_task("Task-other", "Story-2", &[]))
        .unwrap();
    plan.add_task(new_task("Task-dependent", "Story-2", &["Task-0", "Task-4"]))
        .unwrap();
    approve_plan(&mut plan);
    for (index, state) in states.iter().enumerate() {
        for &step in path_to(*state) {
            change(&mut plan, &format!("Task-{index}"), step).unwrap();
        }
    }

    plan.defer_story(&id("Story-1")).unwrap();

    for (index, state) in states.iter().enumerate() {
        let stored = task(&plan, &format!("Task-{index}"));
        let expected = if *state == Done { Done } else { Retired };
        assert_eq!(stored.state, expected, "task in {state}");
        assert_eq!(stored.wait_reason, None, "task in {state}");
    }
    assert_eq!(task(&plan, "Task-other").state, Planned);
    assert_eq!(task(&plan, "Task-dependent").depends_on, vec![id("Task-4")]);
}

#[test]
fn wfst_fr_00020_refuses_deferring_unknown_story() {
    let mut plan = approved_single_task_plan();
    let refusal = assert_refused_unchanged(&mut plan, |plan| plan.defer_story(&id("Story-9")));
    assert_eq!(refusal, Refusal::UnknownStory(id("Story-9")));
}

#[test]
fn wfst_fr_00031_refuses_deferring_a_deferred_story() {
    let mut plan = approved_single_task_plan();
    plan.defer_story(&id("Story-1")).unwrap();
    let refusal = assert_refused_unchanged(&mut plan, |plan| plan.defer_story(&id("Story-1")));
    assert_eq!(
        refusal,
        Refusal::StoryNotActive {
            story: id("Story-1"),
            placement: StoryPlacement::Deferred
        }
    );
}

/// Criterion text is refused where an identifier is expected,
/// so a definition of done can only hold stable identifiers.
#[test]
fn wfst_fr_00021_criterion_text_is_refused_as_identifier() {
    for value in [
        "User can save the file",
        "AC: save works",
        "GEDT-FR-00012 clause 2",
        "\"Criterion-1\"",
        "Criterion-1,Criterion-2",
    ] {
        let refusal = value.parse::<CriterionId>().unwrap_err();
        assert!(
            matches!(
                refusal,
                Refusal::InvalidIdentifier {
                    kind: "criterion ID",
                    ..
                }
            ),
            "{value:?}"
        );
    }
    for value in [
        "Criterion-1",
        "GEDT-STORY-00004.Criterion-2",
        "GEDT-FR-00012.2",
    ] {
        assert_eq!(value.parse::<CriterionId>().unwrap().as_str(), value);
    }
}

#[test]
fn wfst_ar_00013_refused_state_change_on_unknown_task_leaves_plan_unchanged() {
    let mut plan = approved_single_task_plan();
    for to in TaskState::ALL {
        let refusal = assert_refused_unchanged(&mut plan, |plan| change(plan, "Task-9", to));
        assert_eq!(refusal, Refusal::UnknownTask(id("Task-9")));
    }
}

#[test]
fn wfst_fr_00023_wait_reason_for_other_target_is_refused_without_change() {
    for from in [Planned, InProgress, Verified, Waiting] {
        for to in [Planned, InProgress, Verified, Done, Retired] {
            if !allowed_by_requirement(from, to) {
                continue;
            }
            let mut plan = approved_single_task_plan();
            for &step in path_to(from) {
                change(&mut plan, "Task-1", step).unwrap();
            }
            let refusal = assert_refused_unchanged(&mut plan, |plan| {
                plan.change_task_state(&id("Task-1"), to, reason("stray"))
            });
            assert_eq!(
                refusal,
                Refusal::WaitReasonNotAllowed {
                    task: id("Task-1"),
                    to
                },
                "{from} -> {to}"
            );
        }
    }
}

#[test]
fn wfst_ar_00013_refused_story_and_task_additions_leave_plan_unchanged() {
    let mut plan = approved_single_task_plan();
    assert_refused_unchanged(&mut plan, |plan| {
        plan.add_story(NewStory {
            id: id("Story-1"),
            increment: id("MVP"),
            depends_on: Vec::new(),
        })
    });
    assert_refused_unchanged(&mut plan, |plan| {
        plan.add_story(NewStory {
            id: id("Story-2"),
            increment: id("MVP"),
            depends_on: vec![id("Story-2")],
        })
    });
    let mut new = new_task("Task-2", "Story-1", &["Task-1"]);
    new.covers = vec![id("Req-unknown")];
    let refusal = assert_refused_unchanged(&mut plan, |plan| plan.add_task(new));
    assert_eq!(refusal, Refusal::UnknownRequirement(id("Req-unknown")));
}

fn duplicate(item: &str, list: &'static str, value: &str) -> Refusal {
    Refusal::DuplicateEntry {
        item: item.to_owned(),
        list,
        value: value.to_owned(),
    }
}

#[test]
fn wfst_fr_00070_refuses_task_dependencies_with_a_repeated_id() {
    let mut plan = approved_single_task_plan();
    plan.add_task(new_task("Task-2", "Story-1", &[])).unwrap();
    for depends_on in [
        vec!["Task-1", "Task-1"],
        vec!["Task-1", "Task-2", "Task-1"],
        vec!["Task-2", "Task-1", "Task-1"],
    ] {
        let refusal = assert_refused_unchanged(&mut plan, |plan| {
            plan.add_task(new_task("Task-3", "Story-1", &depends_on))
        });
        assert_eq!(refusal, duplicate("Task-3", "dependencies", "Task-1"));
    }
    plan.add_task(new_task("Task-3", "Story-1", &["Task-1", "Task-2"]))
        .unwrap();
}

/// IDs are compared exactly, so IDs that differ only in case are not repeats.
#[test]
fn wfst_fr_00070_ids_differing_in_case_are_distinct() {
    let mut plan = approved_single_task_plan();
    plan.add_task(new_task("task-1", "Story-1", &[])).unwrap();
    plan.add_task(new_task("Task-3", "Story-1", &["Task-1", "task-1"]))
        .unwrap();
}

#[test]
fn wfst_fr_00072_refuses_definition_of_done_with_a_repeated_criterion() {
    let mut plan = approved_single_task_plan();
    for criteria in [
        vec!["Criterion-1", "Criterion-1"],
        vec!["Criterion-1", "FR-1.2", "Criterion-1"],
    ] {
        let mut new = new_task("Task-2", "Story-1", &[]);
        new.definition_of_done = criteria.iter().map(|c| id(c)).collect();
        let refusal = assert_refused_unchanged(&mut plan, |plan| plan.add_task(new));
        assert_eq!(
            refusal,
            duplicate("Task-2", "definition of done", "Criterion-1")
        );
    }
    let mut new = new_task("Task-2", "Story-1", &[]);
    new.definition_of_done = vec![id("Criterion-1"), id("Criterion-2")];
    plan.add_task(new).unwrap();
}

#[test]
fn wfst_fr_00073_refuses_story_dependencies_with_a_repeated_id() {
    let mut plan = approved_single_task_plan();
    add_story(&mut plan, "Story-2");
    for depends_on in [
        vec!["Story-1", "Story-1"],
        vec!["Story-1", "Story-2", "Story-1"],
    ] {
        let refusal = assert_refused_unchanged(&mut plan, |plan| {
            plan.add_story(NewStory {
                id: id("Story-3"),
                increment: id("MVP"),
                depends_on: depends_on.iter().map(|dep| id(dep)).collect(),
            })
        });
        assert_eq!(refusal, duplicate("Story-3", "dependencies", "Story-1"));
    }
    plan.add_story(NewStory {
        id: id("Story-3"),
        increment: id("MVP"),
        depends_on: vec![id("Story-1"), id("Story-2")],
    })
    .unwrap();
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
