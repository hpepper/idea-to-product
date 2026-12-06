//! Requirement status tests through the public library API.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`:
//! WFST-FR-00050 to WFST-FR-00052, WFST-FR-00054 to WFST-FR-00057, WFST-FR-00071,
//! WFST-FR-00204, and the in-memory part of WFST-AR-00013.
//! The tests of each status change that WFST-FR-00204 allows or refuses are named after
//! WFST-TR-00142, for WFST-STORY-00007-Criterion-2.

use std::fmt::Debug;
use std::str::FromStr;

use devtools::id::RequirementId;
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

/// Brings a requirement without a status to draft, approved, or retired
/// through the changes WFST-FR-00204 accepts.
fn reach(plan: &mut Plan, req: &str, status: RequirementStatus) {
    let path: &[RequirementStatus] = match status {
        Draft => &[Draft],
        Approved => &[Draft, Approved],
        Retired => &[Draft, Retired],
        Superseded => unreachable!("a supersession names its replacement"),
    };
    for &step in path {
        plan.set_requirement_status(id(req), step, None).unwrap();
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
    reach(&mut plan, "Req-new", Approved);
    for (req, name) in [
        ("Req-1", "draft"),
        ("Req-1", "approved"),
        ("Req-1", "draft"),
        ("Req-1", "approved"),
        ("Req-2", "draft"),
        ("Req-2", "retired"),
    ] {
        let status: RequirementStatus = name.parse().unwrap();
        plan.set_requirement_status(id(req), status, None).unwrap();
        assert_eq!(status_of(&plan, req).name(), name);
    }
    plan.set_requirement_status(id("Req-1"), Superseded, Some(id("Req-new")))
        .unwrap();
    assert_eq!(status_of(&plan, "Req-1").name(), "superseded");
    assert_eq!(
        plan.requirements().len(),
        3,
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
    reach(&mut plan, "Req-ok", Approved);
    reach(&mut plan, "Req-draft", Draft);
    reach(&mut plan, "Req-retired", Retired);
    reach(&mut plan, "Req-old", Approved);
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
fn wfst_fr_00052_stores_replacement_of_superseded_requirement() {
    let mut plan = Plan::default();
    reach(&mut plan, "Req-2", Approved);
    reach(&mut plan, "Req-1", Approved);
    assert_eq!(plan.requirement(&id("Req-1")).unwrap().superseded_by, None);
    plan.set_requirement_status(id("Req-1"), Superseded, Some(id("Req-2")))
        .unwrap();
    let stored = plan.requirement(&id("Req-1")).unwrap();
    assert_eq!(stored.status, Superseded);
    assert_eq!(stored.superseded_by, Some(id("Req-2")));
}

#[test]
fn wfst_fr_00052_refuses_supersession_without_replacement() {
    let mut plan = Plan::default();
    reach(&mut plan, "Req-1", Approved);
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
    reach(&mut plan, "Req-2", Approved);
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
    reach(&mut plan, "Req-1", Approved);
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
        reach(&mut plan, "Req-1", status);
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
    reach(&mut plan, "Req-1", Approved);
    reach(&mut plan, "Req-ok", Approved);
    reach(&mut plan, "Req-draft", Draft);
    reach(&mut plan, "Req-retired", Retired);
    reach(&mut plan, "Req-old", Approved);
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
    reach(&mut plan, "Req-1", Approved);
    reach(&mut plan, "Req-2", Approved);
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

/// Brings Req-1 to `from` through changes WFST-FR-00204 accepts,
/// and adds the approved replacement Req-new that a supersession names.
fn plan_with_req_1(from: Option<RequirementStatus>) -> Plan {
    let mut plan = Plan::default();
    reach(&mut plan, "Req-new", Approved);
    match from {
        None => {}
        Some(Superseded) => {
            reach(&mut plan, "Req-1", Approved);
            plan.set_requirement_status(id("Req-1"), Superseded, Some(id("Req-new")))
                .unwrap();
        }
        Some(status) => reach(&mut plan, "Req-1", status),
    }
    plan
}

fn replacement_for(to: RequirementStatus) -> Option<RequirementId> {
    (to == Superseded).then(|| id("Req-new"))
}

fn assert_change_accepted(from: Option<RequirementStatus>, to: RequirementStatus) {
    let mut plan = plan_with_req_1(from);
    plan.set_requirement_status(id("Req-1"), to, replacement_for(to))
        .unwrap();
    let stored = plan.requirement(&id("Req-1")).unwrap();
    assert_eq!(stored.status, to);
    assert_eq!(stored.superseded_by, replacement_for(to));
}

fn assert_change_refused(from: Option<RequirementStatus>, to: RequirementStatus) {
    let mut plan = plan_with_req_1(from);
    let refusal = assert_refused_unchanged(&mut plan, |plan| {
        plan.set_requirement_status(id("Req-1"), to, replacement_for(to))
    });
    assert_eq!(
        refusal,
        Refusal::RequirementTransitionNotAllowed {
            requirement: id("Req-1"),
            from,
            to
        }
    );
}

/// Generates one test per status change of WFST-FR-00204, each named after WFST-TR-00142,
/// and the list of changes that the tests cover.
macro_rules! status_change_tests {
    ($changes:ident, $check:ident: $($name:ident: $from:expr => $to:expr;)*) => {
        const $changes: &[(Option<RequirementStatus>, RequirementStatus)] = &[$(($from, $to)),*];
        $(
            #[test]
            fn $name() {
                $check($from, $to);
            }
        )*
    };
}

status_change_tests! {
    ACCEPTED, assert_change_accepted:
    wfst_tr_00142_accepts_no_status_to_draft: None => Draft;
    wfst_tr_00142_accepts_draft_to_approved: Some(Draft) => Approved;
    wfst_tr_00142_accepts_draft_to_retired: Some(Draft) => Retired;
    wfst_tr_00142_accepts_approved_to_draft: Some(Approved) => Draft;
    wfst_tr_00142_accepts_approved_to_superseded: Some(Approved) => Superseded;
    wfst_tr_00142_accepts_approved_to_retired: Some(Approved) => Retired;
}

status_change_tests! {
    REFUSED, assert_change_refused:
    wfst_tr_00142_refuses_no_status_to_approved: None => Approved;
    wfst_tr_00142_refuses_no_status_to_superseded: None => Superseded;
    wfst_tr_00142_refuses_no_status_to_retired: None => Retired;
    wfst_tr_00142_refuses_draft_to_draft: Some(Draft) => Draft;
    wfst_tr_00142_refuses_draft_to_superseded: Some(Draft) => Superseded;
    wfst_tr_00142_refuses_approved_to_approved: Some(Approved) => Approved;
    wfst_tr_00142_refuses_superseded_to_draft: Some(Superseded) => Draft;
    wfst_tr_00142_refuses_superseded_to_approved: Some(Superseded) => Approved;
    wfst_tr_00142_refuses_superseded_to_superseded: Some(Superseded) => Superseded;
    wfst_tr_00142_refuses_superseded_to_retired: Some(Superseded) => Retired;
    wfst_tr_00142_refuses_retired_to_draft: Some(Retired) => Draft;
    wfst_tr_00142_refuses_retired_to_approved: Some(Retired) => Approved;
    wfst_tr_00142_refuses_retired_to_superseded: Some(Retired) => Superseded;
    wfst_tr_00142_refuses_retired_to_retired: Some(Retired) => Retired;
}

/// A status added to `RequirementStatus::ALL` without its tests, or a change listed twice,
/// fails here, so every status change keeps exactly one test.
#[test]
fn wfst_tr_00142_every_status_change_has_exactly_one_test() {
    let from_statuses = std::iter::once(None).chain(RequirementStatus::ALL.map(Some));
    for from in from_statuses {
        for to in RequirementStatus::ALL {
            let tests = ACCEPTED
                .iter()
                .chain(REFUSED)
                .filter(|&&change| change == (from, to))
                .count();
            assert_eq!(tests, 1, "{from:?} -> {to} has {tests} tests");
        }
    }
    assert_eq!(ACCEPTED.len(), 6);
    assert_eq!(REFUSED.len(), 14);
}
