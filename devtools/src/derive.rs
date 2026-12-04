//! States that follow from the stored task states and story fields.
//!
//! Nothing here is stored, so a derived state can never disagree with the task states.
//! See the Design principles of `devtools/docs/proposed_statemachine_draft.md`.

use crate::id::{IncrementId, RequirementId, StoryId};
use crate::model::{Acceptance, RequirementStatus, Story, StoryPlacement, StoryState, TaskState};
use crate::plan::Plan;

/// Coverage of one approved requirement, WFST-FR-00046 and WFST-FR-00047.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Coverage {
    pub implemented: bool,
    pub verified: bool,
}

impl Plan {
    /// Story state, WFST-FR-00026 and WFST-FR-00027.
    /// Returns None for an unknown story.
    pub fn story_state(&self, id: &StoryId) -> Option<StoryState> {
        self.story(id).map(|story| self.derive_story_state(story))
    }

    fn derive_story_state(&self, story: &Story) -> StoryState {
        match story.placement {
            StoryPlacement::Retired => return StoryState::Retired,
            StoryPlacement::Deferred => return StoryState::Deferred,
            StoryPlacement::Active => {}
        }
        let states: Vec<TaskState> = self
            .tasks()
            .iter()
            .filter(|task| task.story == story.id && task.state != TaskState::Retired)
            .map(|task| task.state)
            .collect();
        // An empty list makes `all` true,
        // so a story without tasks counts as every task done, as WFST-FR-00027 requires.
        if states.iter().all(|state| *state == TaskState::Done) {
            return match story.acceptance {
                Acceptance::Passed => StoryState::Done,
                Acceptance::Pending => StoryState::ReadyForAcceptance,
            };
        }
        let mut not_done = states.iter().filter(|state| **state != TaskState::Done);
        if not_done.all(|state| *state == TaskState::Waiting) {
            return StoryState::Waiting;
        }
        if states.iter().all(|state| *state == TaskState::Planned) {
            return StoryState::Planned;
        }
        StoryState::InProgress
    }

    /// Increments that a story names now, in plan order, WFST-FR-00114.
    /// Deferred stories belong to no increment.
    pub fn increments(&self) -> Vec<IncrementId> {
        self.increment_order()
            .iter()
            .filter(|increment| {
                self.stories()
                    .iter()
                    .any(|story| story.increment.as_ref() == Some(*increment))
            })
            .cloned()
            .collect()
    }

    /// An increment is done when every story in it is done or retired, WFST-FR-00032.
    /// Returns None for an increment that no story names,
    /// because an increment exists only while a story names it.
    pub fn increment_done(&self, increment: &IncrementId) -> Option<bool> {
        let mut stories = self
            .stories()
            .iter()
            .filter(|story| story.increment.as_ref() == Some(increment))
            .peekable();
        stories.peek()?;
        Some(stories.all(|story| {
            matches!(
                self.derive_story_state(story),
                StoryState::Done | StoryState::Retired
            )
        }))
    }

    /// Coverage of an approved requirement, WFST-FR-00045 to WFST-FR-00047.
    /// The stories that map to the requirement are the stories of its counted tasks.
    /// Retired tasks, and every task of a retired story, do not count toward coverage.
    /// A requirement without a counted task is neither implemented nor verified.
    /// Returns None for an unknown requirement or one that is not approved.
    pub fn coverage(&self, id: &RequirementId) -> Option<Coverage> {
        if self.requirement(id)?.status != RequirementStatus::Approved {
            return None;
        }
        let covering: Vec<_> = self
            .tasks()
            .iter()
            .filter(|task| {
                task.state != TaskState::Retired
                    && task.covers.contains(id)
                    && self
                        .story(&task.story)
                        .is_some_and(|story| story.placement != StoryPlacement::Retired)
            })
            .collect();
        let implemented =
            !covering.is_empty() && covering.iter().all(|task| task.state == TaskState::Done);
        let verified = !covering.is_empty()
            && covering.iter().all(|task| {
                self.story(&task.story)
                    .is_some_and(|story| story.acceptance == Acceptance::Passed)
            });
        Some(Coverage {
            implemented,
            verified,
        })
    }
}
