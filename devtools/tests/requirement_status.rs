//! Requirement status tests through the public library API.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`:
//! WFST-FR-00050 to WFST-FR-00052, WFST-FR-00054 to WFST-FR-00057, WFST-FR-00071,
//! and the in-memory part of WFST-AR-00013.

use std::fmt::Debug;
use std::str::FromStr;

use devtools::model::{RequirementStatus, TaskKind};
use devtools::plan::{NewStory, NewTask, Plan};
use devtools::refusal::Refusal;

use RequirementStatus::{Approved, Draft, Retired, Superseded};

fn id<T: FromStr>(value: &str) -> T
where
    T::Err: Debug,
{
    value.parse().unwrap()
}

fn plan_with_story() -> Plan {
    let mut plan = Plan::default();
    plan.add_story(NewStory {
        id: id("Story-1"),
        increment: id("MVP"),
        depends_on: Vec::new(),
    })
    .unwrap();
    plan
}

fn task_covering(task_id: &str, covers: &[&str]) -> NewTask {
    NewTask {
        id: id(task_id),
        story: id("Story-1"),
        kind: TaskKind::Story,
        increment: id("MVP"),
        depends_on: Vec::new(),
        definition_of_done: vec![id("Criterion-1")],
        covers: covers.iter().map(|req| id(req)).collect(),
    }
}

fn status_of(plan: &Plan, req: &str) -> RequirementStatus {
    plan.requirement(&id(req)).unwrap().status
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
fn wfst_fr_00050_stores_each_status_and_refuses_other_names() {
    let mut plan = Plan::default();
    plan.set_requirement_status(id("Req-new"), Approved, None)
        .unwrap();
    for name in ["draft", "approved", "retired", "draft", "approved"] {
        let status: RequirementStatus = name.parse().unwrap();
        plan.set_requirement_status(id("Req-1"), status, None)
            .unwrap();
        assert_eq!(status_of(&plan, "Req-1").name(), name);
    }
    plan.set_requirement_status(id("Req-1"), Superseded, Some(id("Req-new")))
        .unwrap();
    assert_eq!(status_of(&plan, "Req-1").name(), "superseded");
    assert_eq!(
        plan.requirements().len(),
        2,
        "status change must not add a record"
    );

    for value in ["", "Approved", "implemented", "verified", "approved "] {
        assert_eq!(
            value.parse::<RequirementStatus>(),
            Err(Refusal::UnknownRequirementStatus(value.to_owned())),
            "{value:?}"
        );
    }
}

#[test]
fn wfst_fr_00051_refuses_task_covering_requirement_in_each_unapproved_status() {
    let mut plan = plan_with_story();
    plan.set_requirement_status(id("Req-ok"), Approved, None)
        .unwrap();
    plan.set_requirement_status(id("Req-draft"), Draft, None)
        .unwrap();
    plan.set_requirement_status(id("Req-retired"), Retired, None)
        .unwrap();
    plan.set_requirement_status(id("Req-old"), Approved, None)
        .unwrap();
    plan.set_requirement_status(id("Req-old"), Superseded, Some(id("Req-ok")))
        .unwrap();

    for (req, status) in [
        ("Req-draft", Draft),
        ("Req-retired", Retired),
        ("Req-old", Superseded),
    ] {
        let refusal = assert_refused_unchanged(&mut plan, |plan| {
            plan.add_task(task_covering("Task-1", &["Req-ok", req]))
        });
        assert_eq!(
            refusal,
            Refusal::RequirementNotApproved {
                requirement: id(req),
                status
            }
        );
    }
    let refusal = assert_refused_unchanged(&mut plan, |plan| {
        plan.add_task(task_covering("Task-1", &["Req-unknown"]))
    });
    assert_eq!(refusal, Refusal::UnknownRequirement(id("Req-unknown")));

    plan.add_task(task_covering("Task-1", &["Req-ok"])).unwrap();
}

#[test]
fn wfst_fr_00051_task_without_covered_requirements_is_accepted() {
    let mut plan = plan_with_story();
    plan.add_task(task_covering("Task-1", &[])).unwrap();
}

#[test]
fn wfst_fr_00052_stores_replacement_and_clears_it_when_status_changes_back() {
    let mut plan = Plan::default();
    plan.set_requirement_status(id("Req-2"), Approved, None)
        .unwrap();
    plan.set_requirement_status(id("Req-1"), Superseded, Some(id("Req-2")))
        .unwrap();
    let stored = plan.requirement(&id("Req-1")).unwrap();
    assert_eq!(stored.status, Superseded);
    assert_eq!(stored.superseded_by, Some(id("Req-2")));

    plan.set_requirement_status(id("Req-1"), Approved, None)
        .unwrap();
    assert_eq!(plan.requirement(&id("Req-1")).unwrap().superseded_by, None);
}

#[test]
fn wfst_fr_00052_refuses_supersession_without_replacement() {
    let mut plan = Plan::default();
    plan.set_requirement_status(id("Req-1"), Approved, None)
        .unwrap();
    let refusal = assert_refused_unchanged(&mut plan, |plan| {
        plan.set_requirement_status(id("Req-1"), Superseded, None)
    });
    assert_eq!(
        refusal,
        Refusal::ReplacementMissing {
            requirement: id("Req-1")
        }
    );
}

#[test]
fn wfst_fr_00057_refuses_replacement_for_other_statuses() {
    let mut plan = Plan::default();
    plan.set_requirement_status(id("Req-2"), Approved, None)
        .unwrap();
    for status in [Draft, Approved, Retired] {
        let refusal = assert_refused_unchanged(&mut plan, |plan| {
            plan.set_requirement_status(id("Req-1"), status, Some(id("Req-2")))
        });
        assert_eq!(
            refusal,
            Refusal::ReplacementNotAllowed {
                requirement: id("Req-1"),
                status
            }
        );
    }
}

#[test]
fn wfst_fr_00054_refuses_task_covering_an_id_that_is_not_a_requirement() {
    let mut plan = plan_with_story();
    plan.set_requirement_status(id("Req-1"), Approved, None)
        .unwrap();
    for (covers, unknown) in [
        (vec!["Req-9"], "Req-9"),
        (vec!["Req-1", "Story-1"], "Story-1"),
        (vec!["req-1"], "req-1"),
    ] {
        let refusal = assert_refused_unchanged(&mut plan, |plan| {
            plan.add_task(task_covering("Task-1", &covers))
        });
        assert_eq!(refusal, Refusal::UnknownRequirement(id(unknown)));
    }
}

#[test]
fn wfst_fr_00055_refuses_requirement_superseded_by_itself() {
    for status in [Draft, Approved, Retired] {
        let mut plan = Plan::default();
        plan.set_requirement_status(id("Req-1"), status, None)
            .unwrap();
        let refusal = assert_refused_unchanged(&mut plan, |plan| {
            plan.set_requirement_status(id("Req-1"), Superseded, Some(id("Req-1")))
        });
        assert_eq!(
            refusal,
            Refusal::SelfReplacement {
                requirement: id("Req-1")
            },
            "from {status}"
        );
    }
}

/// A requirement that is not stored yet cannot name itself either.
#[test]
fn wfst_fr_00055_refuses_self_replacement_of_unknown_requirement() {
    let mut plan = Plan::default();
    let refusal = assert_refused_unchanged(&mut plan, |plan| {
        plan.set_requirement_status(id("Req-1"), Superseded, Some(id("Req-1")))
    });
    assert_eq!(
        refusal,
        Refusal::SelfReplacement {
            requirement: id("Req-1")
        }
    );
}

#[test]
fn wfst_fr_00056_refuses_replacement_that_is_not_an_approved_requirement() {
    let mut plan = Plan::default();
    plan.set_requirement_status(id("Req-1"), Approved, None)
        .unwrap();
    plan.set_requirement_status(id("Req-ok"), Approved, None)
        .unwrap();
    plan.set_requirement_status(id("Req-draft"), Draft, None)
        .unwrap();
    plan.set_requirement_status(id("Req-retired"), Retired, None)
        .unwrap();
    plan.set_requirement_status(id("Req-old"), Approved, None)
        .unwrap();
    plan.set_requirement_status(id("Req-old"), Superseded, Some(id("Req-ok")))
        .unwrap();

    let refusal = assert_refused_unchanged(&mut plan, |plan| {
        plan.set_requirement_status(id("Req-1"), Superseded, Some(id("Req-9")))
    });
    assert_eq!(refusal, Refusal::UnknownRequirement(id("Req-9")));
    for (replacement, status) in [
        ("Req-draft", Draft),
        ("Req-retired", Retired),
        ("Req-old", Superseded),
    ] {
        let refusal = assert_refused_unchanged(&mut plan, |plan| {
            plan.set_requirement_status(id("Req-1"), Superseded, Some(id(replacement)))
        });
        assert_eq!(
            refusal,
            Refusal::RequirementNotApproved {
                requirement: id(replacement),
                status
            }
        );
    }
    plan.set_requirement_status(id("Req-1"), Superseded, Some(id("Req-ok")))
        .unwrap();
}

#[test]
fn wfst_fr_00071_refuses_covered_requirements_with_a_repeated_id() {
    let mut plan = plan_with_story();
    plan.set_requirement_status(id("Req-1"), Approved, None)
        .unwrap();
    plan.set_requirement_status(id("Req-2"), Approved, None)
        .unwrap();
    for covers in [vec!["Req-1", "Req-1"], vec!["Req-1", "Req-2", "Req-1"]] {
        let refusal = assert_refused_unchanged(&mut plan, |plan| {
            plan.add_task(task_covering("Task-1", &covers))
        });
        assert_eq!(
            refusal,
            Refusal::DuplicateEntry {
                item: "Task-1".to_owned(),
                list: "covered requirements",
                value: "Req-1".to_owned()
            }
        );
    }
    plan.add_task(task_covering("Task-1", &["Req-1", "Req-2"]))
        .unwrap();
}
