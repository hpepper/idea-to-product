//! Plan items and their stored states.
//!
//! Only task state and requirement status are stored.
//! Story, increment, and coverage states are derived from them,
//! see the Design principles of `devtools/docs/proposed_statemachine_draft.md`.

use std::fmt;
use std::str::FromStr;

use crate::id::{
    AnswerText, CriterionId, FindingId, IncrementId, ItemKey, QuestionId, RequestId, RequirementId,
    StoryId, TaskId, Text,
};
use crate::refusal::Refusal;

/// Task kinds, WFST-FR-00011.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskKind {
    Story,
    Rework,
    Defect,
    Cleanup,
}

impl TaskKind {
    pub const ALL: [Self; 4] = [Self::Story, Self::Rework, Self::Defect, Self::Cleanup];

    pub fn name(self) -> &'static str {
        match self {
            Self::Story => "story",
            Self::Rework => "rework",
            Self::Defect => "defect",
            Self::Cleanup => "cleanup",
        }
    }
}

impl FromStr for TaskKind {
    type Err = Refusal;

    fn from_str(value: &str) -> Result<Self, Refusal> {
        Self::ALL
            .into_iter()
            .find(|kind| kind.name() == value)
            .ok_or_else(|| Refusal::UnknownTaskKind(value.to_owned()))
    }
}

impl fmt::Display for TaskKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Task states, WFST-FR-00012.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskState {
    Planned,
    InProgress,
    Verified,
    Waiting,
    Done,
    Retired,
}

impl TaskState {
    pub const ALL: [Self; 6] = [
        Self::Planned,
        Self::InProgress,
        Self::Verified,
        Self::Waiting,
        Self::Done,
        Self::Retired,
    ];

    /// Command-line name; hyphenated so that a state is one shell word.
    pub fn name(self) -> &'static str {
        match self {
            Self::Planned => "planned",
            Self::InProgress => "in-progress",
            Self::Verified => "verified",
            Self::Waiting => "waiting",
            Self::Done => "done",
            Self::Retired => "retired",
        }
    }

    /// Transition table of WFST-FR-00013.
    /// Guards that depend on the rest of the plan,
    /// such as dependencies and plan approval, are checked in `Plan::change_task_state`.
    pub fn can_change_to(self, to: Self) -> bool {
        use TaskState::{Done, InProgress, Planned, Retired, Verified, Waiting};
        matches!(
            (self, to),
            (Planned, InProgress)
                | (InProgress, Verified)
                | (Verified, Done)
                | (Verified, InProgress)
                | (Planned | InProgress | Verified, Waiting)
                | (Waiting, Planned)
                | (InProgress | Verified, Planned)
                | (Planned | InProgress | Verified | Waiting, Retired)
        )
    }
}

impl FromStr for TaskState {
    type Err = Refusal;

    fn from_str(value: &str) -> Result<Self, Refusal> {
        Self::ALL
            .into_iter()
            .find(|state| state.name() == value)
            .ok_or_else(|| Refusal::UnknownTaskState(value.to_owned()))
    }
}

impl fmt::Display for TaskState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// A file the task changed, with a one-line summary.
/// A reviewer uses the summary to attribute hunks once the developer report is gone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangedFile {
    pub path: Text,
    pub summary: Text,
}

/// Task fields of WFST-FR-00009.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Task {
    pub id: TaskId,
    pub story: StoryId,
    pub kind: TaskKind,
    pub increment: IncrementId,
    pub depends_on: Vec<TaskId>,
    pub definition_of_done: Vec<CriterionId>,
    pub covers: Vec<RequirementId>,
    pub state: TaskState,
    /// Set exactly when `state` is waiting.
    pub wait_reason: Option<Text>,
    pub changed_files: Vec<ChangedFile>,
    pub open_findings: Vec<Text>,
}

/// Whether a story is in the plan, deferred, or retired.
/// The remaining story states follow from the task states.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoryPlacement {
    Active,
    Deferred,
    Retired,
}

impl fmt::Display for StoryPlacement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Active => "active",
            Self::Deferred => "deferred",
            Self::Retired => "retired",
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Acceptance {
    Pending,
    Passed,
}

/// Story fields of WFST-FR-00025.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Story {
    pub id: StoryId,
    /// None when the story is deferred, or was retired while deferred,
    /// because deferral takes the story out of its increment.
    pub increment: Option<IncrementId>,
    pub depends_on: Vec<StoryId>,
    pub placement: StoryPlacement,
    pub acceptance: Acceptance,
    pub failed_acceptance_passes: u32,
    pub recheck_requirements: Vec<RequirementId>,
    pub waivers: Vec<Text>,
    pub acceptance_test_files: Vec<Text>,
}

/// Requirement statuses, WFST-FR-00050.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequirementStatus {
    Draft,
    Approved,
    Superseded,
    Retired,
}

impl RequirementStatus {
    pub const ALL: [Self; 4] = [Self::Draft, Self::Approved, Self::Superseded, Self::Retired];

    pub fn name(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Approved => "approved",
            Self::Superseded => "superseded",
            Self::Retired => "retired",
        }
    }

    /// Status change table of WFST-FR-00204,
    /// where `None` is a requirement without a status.
    /// Superseded and retired are final, so a requirement ID is never reused,
    /// WFST-STORY-00001-Criterion-7.
    /// The replacement rules of WFST-FR-00052 and WFST-FR-00055 to WFST-FR-00057
    /// are checked in `Plan::set_requirement_status`.
    pub fn can_change(from: Option<Self>, to: Self) -> bool {
        use RequirementStatus::{Approved, Draft, Retired, Superseded};
        matches!(
            (from, to),
            (None, Draft)
                | (Some(Draft), Approved | Retired)
                | (Some(Approved), Draft | Superseded | Retired)
        )
    }
}

impl FromStr for RequirementStatus {
    type Err = Refusal;

    fn from_str(value: &str) -> Result<Self, Refusal> {
        Self::ALL
            .into_iter()
            .find(|status| status.name() == value)
            .ok_or_else(|| Refusal::UnknownRequirementStatus(value.to_owned()))
    }
}

impl fmt::Display for RequirementStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Derived story states, WFST-FR-00026.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoryState {
    Planned,
    InProgress,
    Waiting,
    ReadyForAcceptance,
    Done,
    Deferred,
    Retired,
}

impl StoryState {
    pub fn name(self) -> &'static str {
        match self {
            Self::Planned => "planned",
            Self::InProgress => "in-progress",
            Self::Waiting => "waiting",
            Self::ReadyForAcceptance => "ready-for-acceptance",
            Self::Done => "done",
            Self::Deferred => "deferred",
            Self::Retired => "retired",
        }
    }
}

impl fmt::Display for StoryState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Outcome of one story acceptance pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AcceptanceResult {
    Passed,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Requirement {
    pub id: RequirementId,
    pub status: RequirementStatus,
    /// Set exactly when `status` is superseded, WFST-FR-00052.
    pub superseded_by: Option<RequirementId>,
}

/// A product owner question that waits for an answer, WFST-FR-00120.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    pub id: QuestionId,
    pub item_key: ItemKey,
    pub text: Text,
    pub options: Vec<Text>,
    pub default: Text,
}

/// A recorded product owner answer, WFST-FR-00125.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    pub date: Text,
    pub agent: Text,
    pub question: Text,
    pub answer: AnswerText,
    pub item_key: ItemKey,
    pub question_id: Option<QuestionId>,
    /// The approval marker of WFST-FR-00126:
    /// the answer text alone cannot tell the tool whether it approves the plan.
    pub approves_plan: bool,
}

/// An applied state-changing command,
/// kept so that a repeated request changes nothing and returns the first output,
/// WFST-AR-00049, WFST-FR-00003, WFST-FR-00004, and DD-003.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestRecord {
    pub id: RequestId,
    /// The normalized command: the command words, then every flag in the order given,
    /// without `--app` and its value.
    pub command: Vec<String>,
    /// The standard output of the first run.
    pub output: String,
}

/// A security finding recorded for later, WFST-FR-00160.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub id: FindingId,
    pub date: Text,
    pub agent: Text,
    /// The task or story the reporting agent worked on.
    pub item_key: ItemKey,
    pub location: Text,
    pub text: Text,
    /// The reason it was closed, or None while it is open.
    pub closed: Option<Text>,
    /// The reason of the latest reopen, or None when it was never reopened.
    pub reopened: Option<Text>,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every pair of task states, checked against the list in WFST-FR-00013.
    #[test]
    fn task_transition_table_matches_requirement() {
        use TaskState::{Done, InProgress, Planned, Retired, Verified, Waiting};
        let allowed = [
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
            (Planned, Retired),
            (InProgress, Retired),
            (Verified, Retired),
            (Waiting, Retired),
        ];
        for from in TaskState::ALL {
            for to in TaskState::ALL {
                assert_eq!(
                    from.can_change_to(to),
                    allowed.contains(&(from, to)),
                    "{from} -> {to}"
                );
            }
        }
    }
}
