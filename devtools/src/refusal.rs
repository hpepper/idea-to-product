//! Reasons for refused commands, written to standard error as WFST-AR-00004 requires.

use std::fmt;

use crate::id::{FindingId, IncrementId, ItemKey, QuestionId, RequirementId, StoryId, TaskId};
use crate::model::{RequirementStatus, StoryPlacement, StoryState, TaskState};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    InvalidIdentifier {
        kind: &'static str,
        value: String,
        reason: &'static str,
    },
    InvalidText {
        reason: &'static str,
    },
    UnknownTaskKind(String),
    UnknownTaskState(String),
    UnknownRequirementStatus(String),
    DuplicateStory(StoryId),
    DuplicateTask(TaskId),
    UnknownStory(StoryId),
    UnknownTask(TaskId),
    UnknownRequirement(RequirementId),
    UnknownStoryDependency {
        story: StoryId,
        dependency: StoryId,
    },
    UnknownTaskDependency {
        task: TaskId,
        dependency: TaskId,
    },
    RetiredDependency {
        task: TaskId,
        dependency: TaskId,
    },
    DuplicateEntry {
        item: String,
        list: &'static str,
        value: String,
    },
    SelfReplacement {
        requirement: RequirementId,
    },
    ReservedId {
        kind: &'static str,
        value: String,
    },
    UnnamedIncrement {
        task: TaskId,
        increment: IncrementId,
    },
    IdUsedByOtherKind {
        kind: &'static str,
        value: String,
        used_by: &'static str,
    },
    DuplicateQuestion(QuestionId),
    UnknownQuestion(QuestionId),
    ItemKeyMismatch {
        question: QuestionId,
        expected: ItemKey,
        actual: ItemKey,
    },
    ApprovalMarkerNotPlan(ItemKey),
    QuestionWithoutOptions(QuestionId),
    UnknownItem(ItemKey),
    UnknownFinding(FindingId),
    FindingAlreadyClosed(FindingId),
    FindingAlreadyOpen(FindingId),
    TaskNotUpdatable {
        task: TaskId,
        state: TaskState,
    },
    DependencyCycle {
        task: TaskId,
        dependency: TaskId,
    },
    DefaultNotAnOption(QuestionId),
    StoryNotActive {
        story: StoryId,
        placement: StoryPlacement,
    },
    StoryAlreadyRetired(StoryId),
    StoryNotDeferred {
        story: StoryId,
        placement: StoryPlacement,
    },
    StoryNotReadyForAcceptance {
        story: StoryId,
        state: StoryState,
    },
    RequirementNotApproved {
        requirement: RequirementId,
        status: RequirementStatus,
    },
    TransitionNotAllowed {
        task: TaskId,
        from: TaskState,
        to: TaskState,
    },
    DependencyNotDone {
        task: TaskId,
        dependency: TaskId,
        state: TaskState,
    },
    PlanNotApproved {
        task: TaskId,
    },
    WaitReasonMissing {
        task: TaskId,
    },
    WaitReasonNotAllowed {
        task: TaskId,
        to: TaskState,
    },
    ReplacementMissing {
        requirement: RequirementId,
    },
    ReplacementNotAllowed {
        requirement: RequirementId,
        status: RequirementStatus,
    },
    /// `from` is `None` for a requirement without a status.
    RequirementTransitionNotAllowed {
        requirement: RequirementId,
        from: Option<RequirementStatus>,
        to: RequirementStatus,
    },
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Refused values come from the caller,
        // so they are escaped and shortened to keep the terminal and logs readable.
        match self {
            Self::InvalidIdentifier {
                kind,
                value,
                reason,
            } => write!(f, "invalid {kind} '{}': {reason}", shown(value)),
            Self::InvalidText { reason } => write!(f, "invalid text: {reason}"),
            Self::UnknownTaskKind(value) => write!(
                f,
                "unknown task kind '{}'; expected story, rework, defect, or cleanup",
                shown(value)
            ),
            Self::UnknownTaskState(value) => write!(
                f,
                "unknown task state '{}'; expected planned, in-progress, verified, waiting, done, or retired",
                shown(value)
            ),
            Self::UnknownRequirementStatus(value) => write!(
                f,
                "unknown requirement status '{}'; expected draft, approved, superseded, or retired",
                shown(value)
            ),
            Self::DuplicateStory(id) => write!(f, "story {id} already exists"),
            Self::DuplicateTask(id) => write!(f, "task {id} already exists"),
            Self::UnknownStory(id) => write!(f, "story {id} does not exist"),
            Self::UnknownTask(id) => write!(f, "task {id} does not exist"),
            Self::UnknownRequirement(id) => write!(f, "requirement {id} does not exist"),
            Self::UnknownStoryDependency { story, dependency } => write!(
                f,
                "story {story} depends on {dependency}, which is not a story of this application"
            ),
            Self::UnknownTaskDependency { task, dependency } => write!(
                f,
                "task {task} depends on {dependency}, which is not a task of this application"
            ),
            Self::RetiredDependency { task, dependency } => write!(
                f,
                "task {task} cannot depend on {dependency}, which is retired and can never be done"
            ),
            Self::DuplicateEntry { item, list, value } => {
                write!(f, "{item} lists {value} more than once in its {list}")
            }
            Self::ReservedId { kind, value } => {
                write!(f, "{kind} '{value}' is reserved for the plan approval")
            }
            Self::UnnamedIncrement { task, increment } => write!(
                f,
                "task {task} names increment {increment}, which no story names"
            ),
            Self::IdUsedByOtherKind {
                kind,
                value,
                used_by,
            } => write!(
                f,
                "{kind} ID {value} is already the ID of a {used_by}; IDs must be unique across stories, tasks, and requirements"
            ),
            Self::DuplicateQuestion(id) => write!(f, "question ID {id} is already used"),
            Self::UnknownQuestion(id) => write!(f, "question {id} is not pending"),
            Self::ItemKeyMismatch {
                question,
                expected,
                actual,
            } => write!(
                f,
                "question {question} is about {expected}, but the answer is about {actual}"
            ),
            Self::TaskNotUpdatable { task, state } => {
                write!(f, "task {task} is {state} and can no longer be updated")
            }
            Self::DependencyCycle { task, dependency } if task == dependency => {
                write!(f, "task {task} cannot depend on itself")
            }
            Self::DependencyCycle { task, dependency } => write!(
                f,
                "task {task} cannot depend on {dependency}, which already depends on {task}"
            ),
            Self::UnknownItem(key) => write!(f, "{key} is not a task or story of this application"),
            Self::UnknownFinding(id) => write!(f, "finding {id} does not exist"),
            Self::FindingAlreadyClosed(id) => write!(f, "finding {id} is already closed"),
            Self::FindingAlreadyOpen(id) => write!(f, "finding {id} is open"),
            Self::QuestionWithoutOptions(id) => {
                write!(f, "question {id} needs at least one option")
            }
            Self::DefaultNotAnOption(id) => {
                write!(f, "the default of question {id} is not one of its options")
            }
            Self::ApprovalMarkerNotPlan(key) => write!(
                f,
                "an answer about {key} cannot approve the plan; the approval needs item key plan"
            ),
            Self::SelfReplacement { requirement } => {
                write!(
                    f,
                    "requirement {requirement} cannot be superseded by itself"
                )
            }
            Self::StoryNotActive { story, placement } => {
                write!(f, "story {story} is {placement}, not active")
            }
            Self::StoryAlreadyRetired(story) => write!(f, "story {story} is already retired"),
            Self::StoryNotDeferred { story, placement } => {
                write!(f, "story {story} is {placement}, not deferred")
            }
            Self::StoryNotReadyForAcceptance { story, state } => write!(
                f,
                "story {story} is {state}; an acceptance result needs ready-for-acceptance"
            ),
            Self::RequirementNotApproved {
                requirement,
                status,
            } => write!(
                f,
                "requirement {requirement} is {status}; a task covers approved requirements only"
            ),
            Self::TransitionNotAllowed { task, from, to } => {
                write!(f, "task {task} cannot change from {from} to {to}")
            }
            Self::DependencyNotDone {
                task,
                dependency,
                state,
            } => write!(
                f,
                "task {task} cannot start: dependency {dependency} is {state}"
            ),
            Self::PlanNotApproved { task } => {
                write!(f, "task {task} cannot start: no plan approval is recorded")
            }
            Self::WaitReasonMissing { task } => {
                write!(
                    f,
                    "task {task} cannot change to waiting without a wait reason"
                )
            }
            Self::WaitReasonNotAllowed { task, to } => write!(
                f,
                "task {task} takes a wait reason only when it changes to waiting, not to {to}"
            ),
            Self::ReplacementMissing { requirement } => write!(
                f,
                "requirement {requirement} cannot be superseded without the ID that replaces it"
            ),
            Self::ReplacementNotAllowed {
                requirement,
                status,
            } => write!(
                f,
                "requirement {requirement} takes a replacement ID only when superseded, not when {status}"
            ),
            Self::RequirementTransitionNotAllowed {
                requirement,
                from,
                to,
            } => {
                let from = from.map_or("no status", RequirementStatus::name);
                write!(
                    f,
                    "requirement {requirement} cannot change from {from} to {to}"
                )
            }
        }
    }
}

impl std::error::Error for Refusal {}

/// Longest part of a refused value that a refusal message repeats.
const SHOWN_VALUE_MAX_CHARS: usize = 64;

/// Escapes a refused caller value and cuts it to `SHOWN_VALUE_MAX_CHARS` characters,
/// so a hostile or huge argument cannot flood or corrupt standard error,
/// WFST-AR-00098 and WFST-AR-00071.
pub fn shown(value: &str) -> String {
    let mut chars = value.chars();
    let head: String = chars.by_ref().take(SHOWN_VALUE_MAX_CHARS).collect();
    let ellipsis = if chars.next().is_some() { "..." } else { "" };
    format!("{}{ellipsis}", crate::id::escape_hidden(&head))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shown_escapes_control_and_format_characters() {
        let text = shown("a\u{1b}[31m\u{202E}\u{2028}b");
        assert!(
            !text.chars().any(|c| c.is_control() || c > '\u{7F}'),
            "{text}"
        );
    }

    #[test]
    fn shown_cuts_long_values() {
        assert_eq!(shown(&"x".repeat(64)), "x".repeat(64));
        assert_eq!(shown(&"x".repeat(65)), format!("{}...", "x".repeat(64)));
    }
}
