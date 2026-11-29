//! Plan order, the next work answer, and the gate lines.
//!
//! The orchestrator acts on these answers in a fixed order:
//! it records the change, runs the gate lines, then takes the next work.

use crate::id::{IncrementId, RequirementId, StoryId, TaskId, Text};
use crate::model::{Question, Story, StoryPlacement, StoryState, Task, TaskState};
use crate::plan::Plan;

/// Failed acceptance passes after which the tool asks the product owner, WFST-FR-00100.
pub const FAILED_PASS_LIMIT: u32 = 3;

/// Fixed question text of the plan approval, WFST-FR-00104.
pub const PLAN_APPROVAL_QUESTION: &str = "Approve the plan so that work can start?";
pub const PLAN_APPROVAL_OPTIONS: [&str; 2] = ["approve", "reject"];
pub const PLAN_APPROVAL_DEFAULT: &str = "approve";

/// Options of the failed acceptance question, WFST-FR-00105.
pub const FAILED_ACCEPTANCE_OPTIONS: [&str; 3] = ["continue", "wait", "stop"];
pub const FAILED_ACCEPTANCE_DEFAULT: &str = "continue";

/// The next work of a plan, WFST-FR-00100 to WFST-FR-00110.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NextWork {
    /// Every pending question, in the order the questions were added, WFST-FR-00103.
    PendingQuestions(Vec<Question>),
    /// The fixed plan approval question, WFST-FR-00104.
    PlanApproval,
    /// A story with `FAILED_PASS_LIMIT` or more failed acceptance passes, WFST-FR-00105.
    FailedAcceptance { story: StoryId, failed_passes: u32 },
    /// WFST-FR-00106.
    StoryAcceptance {
        story: StoryId,
        recheck_requirements: Vec<RequirementId>,
    },
    /// A planned or in progress task, WFST-FR-00101 and WFST-FR-00107.
    HandOffToDeveloper(TaskId),
    /// A verified task, WFST-FR-00102 and WFST-FR-00107.
    HandOffToTester(TaskId),
    /// WFST-FR-00108 and WFST-FR-00109.
    PlanWaiting {
        tasks: Vec<BlockedTask>,
        stories: Vec<BlockedStory>,
    },
    /// WFST-FR-00110.
    PlanComplete,
}

impl NextWork {
    /// The signal name the agents read.
    pub fn signal(&self) -> &'static str {
        match self {
            Self::PendingQuestions(_) | Self::PlanApproval | Self::FailedAcceptance { .. } => {
                "Ask product owner"
            }
            Self::StoryAcceptance { .. } => "Story acceptance",
            Self::HandOffToDeveloper(_) => "Hand off to developer",
            Self::HandOffToTester(_) => "Hand off to tester",
            Self::PlanWaiting { .. } => "Plan waiting",
            Self::PlanComplete => "Plan complete",
        }
    }
}

/// Why a task cannot start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Blocker {
    WaitReason(Text),
    /// Every dependency of the task that is not done, with its state.
    Dependencies(Vec<(TaskId, TaskState)>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockedTask {
    pub task: TaskId,
    pub blocker: Blocker,
}

/// A story that is ready for acceptance but waits for the stories it depends on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockedStory {
    pub story: StoryId,
    pub dependencies: Vec<(StoryId, StoryState)>,
}

/// A line that the orchestrator turns into a product owner gate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GateLine {
    StoryDone(StoryId),
    IncrementDone(IncrementId),
}

impl Plan {
    /// Rank of an increment in plan order; an unknown or missing increment sorts last.
    fn increment_rank(&self, increment: Option<&IncrementId>) -> usize {
        increment
            .and_then(|increment| self.increment_order().iter().position(|i| i == increment))
            .unwrap_or(usize::MAX)
    }

    /// Stories by increment, then by the order they were added, WFST-FR-00115.
    /// Stories without an increment come last.
    pub fn stories_in_plan_order(&self) -> Vec<&Story> {
        let mut stories: Vec<&Story> = self.stories().iter().collect();
        stories.sort_by_key(|story| self.increment_rank(story.increment.as_ref()));
        stories
    }

    /// Tasks by increment, then by the order they were added, WFST-FR-00116.
    pub fn tasks_in_plan_order(&self) -> Vec<&Task> {
        let mut tasks: Vec<&Task> = self.tasks().iter().collect();
        tasks.sort_by_key(|task| self.increment_rank(Some(&task.increment)));
        tasks
    }

    /// The next work, as the first match in the order of WFST-FR-00100.
    pub fn next_work(&self) -> NextWork {
        if !self.questions().is_empty() {
            return NextWork::PendingQuestions(self.questions().to_vec());
        }
        if !self.is_approved() {
            return NextWork::PlanApproval;
        }
        let stories = self.stories_in_plan_order();
        if let Some(story) = stories.iter().find(|story| {
            story.placement == StoryPlacement::Active
                && story.failed_acceptance_passes >= FAILED_PASS_LIMIT
        }) {
            return NextWork::FailedAcceptance {
                story: story.id.clone(),
                failed_passes: story.failed_acceptance_passes,
            };
        }
        if let Some(story) = stories.iter().find(|story| {
            self.story_state(&story.id) == Some(StoryState::ReadyForAcceptance)
                && self.blocking_story_dependencies(story).is_empty()
        }) {
            return NextWork::StoryAcceptance {
                story: story.id.clone(),
                recheck_requirements: story.recheck_requirements.clone(),
            };
        }
        let tasks = self.tasks_in_plan_order();
        if let Some(task) = tasks.iter().find(|task| {
            matches!(
                task.state,
                TaskState::Planned | TaskState::InProgress | TaskState::Verified
            ) && self.blocking_task_dependencies(task).is_empty()
        }) {
            return match task.state {
                TaskState::Verified => NextWork::HandOffToTester(task.id.clone()),
                _ => NextWork::HandOffToDeveloper(task.id.clone()),
            };
        }
        let open_story_remains = stories.iter().any(|story| {
            !matches!(
                self.story_state(&story.id),
                Some(StoryState::Done | StoryState::Retired | StoryState::Deferred)
            )
        });
        if !open_story_remains {
            return NextWork::PlanComplete;
        }
        NextWork::PlanWaiting {
            tasks: tasks
                .iter()
                .filter(|task| !matches!(task.state, TaskState::Done | TaskState::Retired))
                .map(|task| BlockedTask {
                    task: task.id.clone(),
                    blocker: match &task.wait_reason {
                        Some(reason) => Blocker::WaitReason(reason.clone()),
                        None => Blocker::Dependencies(self.blocking_task_dependencies(task)),
                    },
                })
                .collect(),
            stories: stories
                .iter()
                .filter(|story| self.story_state(&story.id) == Some(StoryState::ReadyForAcceptance))
                .map(|story| BlockedStory {
                    story: story.id.clone(),
                    dependencies: self.blocking_story_dependencies(story),
                })
                .collect(),
        }
    }

    fn blocking_task_dependencies(&self, task: &Task) -> Vec<(TaskId, TaskState)> {
        task.depends_on
            .iter()
            .filter_map(|dependency| {
                let state = self.task(dependency)?.state;
                (state != TaskState::Done).then(|| (dependency.clone(), state))
            })
            .collect()
    }

    /// A deferred dependency is not done, WFST-FR-00096.
    /// Retired stories are already gone from every dependency list, WFST-FR-00095.
    fn blocking_story_dependencies(&self, story: &Story) -> Vec<(StoryId, StoryState)> {
        story
            .depends_on
            .iter()
            .filter_map(|dependency| {
                let state = self.story_state(dependency)?;
                (state != StoryState::Done).then(|| (dependency.clone(), state))
            })
            .collect()
    }
}

/// Gate lines for one accepted command, WFST-FR-00111 and WFST-FR-00112:
/// every `Story done` line in plan order, then every `Increment done` line in plan order.
/// `before` is the plan before the command and `after` the plan after it.
pub fn gate_lines(before: &Plan, after: &Plan) -> Vec<GateLine> {
    let mut lines: Vec<GateLine> = after
        .stories_in_plan_order()
        .into_iter()
        .filter(|story| {
            after.story_state(&story.id) == Some(StoryState::Done)
                && before.story_state(&story.id) != Some(StoryState::Done)
        })
        .map(|story| GateLine::StoryDone(story.id.clone()))
        .collect();
    lines.extend(
        after
            .increment_order()
            .iter()
            .filter(|increment| {
                // An increment whose stories are all retired delivered nothing.
                let delivers = after.stories().iter().any(|story| {
                    story.increment.as_ref() == Some(*increment)
                        && story.placement != StoryPlacement::Retired
                });
                delivers
                    && after.increment_done(increment) == Some(true)
                    && before.increment_done(increment) != Some(true)
            })
            .map(|increment| GateLine::IncrementDone(increment.clone())),
    );
    lines
}
