//! The plan of one application and every operation that changes it.
//!
//! Each operation checks all its preconditions before it changes anything.
//! A refused operation therefore leaves the plan unchanged, as WFST-AR-00013 requires.

use crate::id::{
    CriterionId, FindingId, IncrementId, ItemKey, PLAN_KEY, QuestionId, RequestId, RequirementId,
    StoryId, TaskId, Text,
};
use crate::model::{
    Acceptance, AcceptanceResult, Answer, ChangedFile, Finding, Question, RequestRecord,
    Requirement, RequirementStatus, Story, StoryPlacement, StoryState, Task, TaskKind, TaskState,
};
use crate::refusal::Refusal;

/// Input of `Plan::add_story`.
/// Duplicate story dependencies are refused, WFST-FR-00073.
#[derive(Clone, Debug)]
pub struct NewStory {
    pub id: StoryId,
    pub increment: IncrementId,
    pub depends_on: Vec<StoryId>,
}

/// Input of `Plan::add_task`.
#[derive(Clone, Debug)]
pub struct NewTask {
    pub id: TaskId,
    pub story: StoryId,
    pub kind: TaskKind,
    pub increment: IncrementId,
    pub depends_on: Vec<TaskId>,
    pub definition_of_done: Vec<CriterionId>,
    pub covers: Vec<RequirementId>,
}

/// Input of `Plan::update_task`: each list that is given replaces the stored list.
#[derive(Clone, Debug, Default)]
pub struct TaskUpdate {
    pub depends_on: Option<Vec<TaskId>>,
    pub definition_of_done: Option<Vec<CriterionId>>,
    pub covers: Option<Vec<RequirementId>>,
}

/// Input of `Plan::record_finding`.
#[derive(Clone, Debug)]
pub struct NewFinding {
    pub agent: Text,
    pub item_key: ItemKey,
    pub location: Text,
    pub text: Text,
}

/// Input of `Plan::add_question`.
#[derive(Clone, Debug)]
pub struct NewQuestion {
    pub id: QuestionId,
    pub item_key: ItemKey,
    pub text: Text,
    pub options: Vec<Text>,
    pub default: Text,
}

/// Stories and tasks are kept in the order they were added.
/// Plan order, WFST-FR-00114 to WFST-FR-00116, sorts them by increment on top of that.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    plan_approved: bool,
    stories: Vec<Story>,
    tasks: Vec<Task>,
    requirements: Vec<Requirement>,
    /// Every increment in the order a story first named it, WFST-FR-00114.
    /// An increment stays here after no story names it, so its place never changes.
    increment_order: Vec<IncrementId>,
    questions: Vec<Question>,
    answers: Vec<Answer>,
    requests: Vec<RequestRecord>,
    findings: Vec<Finding>,
}

/// Every stored part of a plan, each list in the order its items were added.
/// Derived states and the plan approval are not parts: they follow from these.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlanParts {
    pub increment_order: Vec<IncrementId>,
    pub requirements: Vec<Requirement>,
    pub stories: Vec<Story>,
    pub tasks: Vec<Task>,
    pub questions: Vec<Question>,
    pub answers: Vec<Answer>,
    pub requests: Vec<RequestRecord>,
    pub findings: Vec<Finding>,
}

impl Plan {
    /// The stored parts, for the state file.
    pub fn to_parts(&self) -> PlanParts {
        PlanParts {
            increment_order: self.increment_order.clone(),
            requirements: self.requirements.clone(),
            stories: self.stories.clone(),
            tasks: self.tasks.clone(),
            questions: self.questions.clone(),
            answers: self.answers.clone(),
            requests: self.requests.clone(),
            findings: self.findings.clone(),
        }
    }

    /// Builds a plan from parts that the state file reader has already checked.
    /// The plan approval follows from the recorded answers, WFST-FR-00126.
    pub(crate) fn from_checked_parts(parts: PlanParts) -> Self {
        let plan_approved = parts
            .answers
            .iter()
            .any(|answer| answer.approves_plan && answer.item_key.as_str() == PLAN_KEY);
        Self {
            plan_approved,
            stories: parts.stories,
            tasks: parts.tasks,
            requirements: parts.requirements,
            increment_order: parts.increment_order,
            questions: parts.questions,
            answers: parts.answers,
            requests: parts.requests,
            findings: parts.findings,
        }
    }

    /// Security findings in the order they were recorded.
    pub fn findings(&self) -> &[Finding] {
        &self.findings
    }

    /// The recorded finding with exactly this location and text, open or closed,
    /// WFST-FR-00161 and WFST-FR-00162.
    pub fn find_finding(&self, location: &Text, text: &Text) -> Option<&Finding> {
        self.findings
            .iter()
            .find(|finding| &finding.location == location && &finding.text == text)
    }

    /// Records a security finding for later and returns its ID, WFST-FR-00160.
    /// The item is checked first, WFST-FR-00166,
    /// so a report naming an unknown item is refused,
    /// even when the same finding is already recorded.
    /// A finding with the same location and text is not recorded twice, WFST-FR-00165:
    /// the ID of the existing one comes back, with `false` for "not new".
    /// The tool numbers new findings in the order they are recorded, WFST-FR-00163.
    pub fn record_finding(
        &mut self,
        new: NewFinding,
        date: Text,
    ) -> Result<(FindingId, bool), Refusal> {
        let key = new.item_key.as_str();
        let exists = self.tasks.iter().any(|task| task.id.as_str() == key)
            || self.stories.iter().any(|story| story.id.as_str() == key);
        if !exists {
            return Err(Refusal::UnknownItem(new.item_key));
        }
        if let Some(existing) = self.find_finding(&new.location, &new.text) {
            return Ok((existing.id.clone(), false));
        }
        let id: FindingId = format!("Finding-{}", self.findings.len() + 1)
            .parse()
            .expect("a generated finding ID is a valid identifier");
        self.findings.push(Finding {
            id: id.clone(),
            date,
            agent: new.agent,
            item_key: new.item_key,
            location: new.location,
            text: new.text,
            closed: None,
            reopened: None,
        });
        Ok((id, true))
    }

    /// Closes an open finding with a reason, dropping any reopen reason;
    /// the finding stays recorded.
    pub fn close_finding(&mut self, id: &FindingId, reason: Text) -> Result<(), Refusal> {
        let finding = self
            .findings
            .iter_mut()
            .find(|finding| &finding.id == id)
            .ok_or_else(|| Refusal::UnknownFinding(id.clone()))?;
        if finding.closed.is_some() {
            return Err(Refusal::FindingAlreadyClosed(id.clone()));
        }
        finding.closed = Some(reason);
        finding.reopened = None;
        Ok(())
    }

    /// Reopens a closed finding, for example after a regression;
    /// the close reason is dropped and the reopen reason is kept.
    pub fn reopen_finding(&mut self, id: &FindingId, reason: Text) -> Result<(), Refusal> {
        let finding = self
            .findings
            .iter_mut()
            .find(|finding| &finding.id == id)
            .ok_or_else(|| Refusal::UnknownFinding(id.clone()))?;
        if finding.closed.is_none() {
            return Err(Refusal::FindingAlreadyOpen(id.clone()));
        }
        finding.closed = None;
        finding.reopened = Some(reason);
        Ok(())
    }

    /// The applied request with this ID, if any.
    pub fn request(&self, id: &RequestId) -> Option<&RequestRecord> {
        self.requests.iter().find(|request| &request.id == id)
    }

    /// The plan revision, WFST-FR-00195: the number of applied requests.
    /// Each accepted change raises it by one; a replay or a refusal leaves it unchanged.
    pub fn revision(&self) -> usize {
        self.requests.len()
    }

    /// Records an applied request.
    /// The caller has checked that the ID is new, WFST-FR-00003 and WFST-FR-00004.
    pub fn record_request(&mut self, request: RequestRecord) {
        self.requests.push(request);
    }

    pub fn is_approved(&self) -> bool {
        self.plan_approved
    }

    pub fn stories(&self) -> &[Story] {
        &self.stories
    }

    pub fn tasks(&self) -> &[Task] {
        &self.tasks
    }

    pub fn requirements(&self) -> &[Requirement] {
        &self.requirements
    }

    pub fn story(&self, id: &StoryId) -> Option<&Story> {
        self.stories.iter().find(|story| &story.id == id)
    }

    pub fn task(&self, id: &TaskId) -> Option<&Task> {
        self.tasks.iter().find(|task| &task.id == id)
    }

    pub fn requirement(&self, id: &RequirementId) -> Option<&Requirement> {
        self.requirements.iter().find(|req| &req.id == id)
    }

    /// Every increment in the order a story first named it.
    pub fn increment_order(&self) -> &[IncrementId] {
        &self.increment_order
    }

    /// Pending questions in the order they were added.
    pub fn questions(&self) -> &[Question] {
        &self.questions
    }

    /// Recorded answers in the order they were recorded.
    pub fn answers(&self) -> &[Answer] {
        &self.answers
    }

    /// Every recorded answer that settles the item, WFST-FR-00041.
    pub fn answers_for(&self, item_key: &ItemKey) -> Vec<&Answer> {
        self.answers
            .iter()
            .filter(|answer| &answer.item_key == item_key)
            .collect()
    }

    /// Stores a pending question, WFST-FR-00120 and WFST-FR-00121.
    /// A question ID is never reused, so one answer can never point at two questions.
    pub fn add_question(&mut self, new: NewQuestion) -> Result<(), Refusal> {
        let used = self.questions.iter().any(|question| question.id == new.id)
            || self
                .answers
                .iter()
                .any(|answer| answer.question_id.as_ref() == Some(&new.id));
        if used {
            return Err(Refusal::DuplicateQuestion(new.id));
        }
        if new.options.is_empty() {
            return Err(Refusal::QuestionWithoutOptions(new.id));
        }
        if !new.options.contains(&new.default) {
            return Err(Refusal::DefaultNotAnOption(new.id));
        }
        self.questions.push(Question {
            id: new.id,
            item_key: new.item_key,
            text: new.text,
            options: new.options,
            default: new.default,
        });
        Ok(())
    }

    /// Records a product owner answer verbatim, WFST-FR-00125.
    /// Refusals: WFST-FR-00123, WFST-FR-00124, and WFST-FR-00127.
    /// Effects: the answered question is removed, WFST-FR-00122;
    /// the plan approval is recorded, WFST-FR-00126;
    /// and the answer to the failed acceptance question of a story resets its count,
    /// WFST-FR-00199.
    pub fn record_answer(&mut self, answer: Answer) -> Result<(), Refusal> {
        if answer.approves_plan && answer.item_key.as_str() != PLAN_KEY {
            return Err(Refusal::ApprovalMarkerNotPlan(answer.item_key));
        }
        if let Some(question_id) = &answer.question_id {
            let question = self
                .questions
                .iter()
                .find(|question| &question.id == question_id)
                .ok_or_else(|| Refusal::UnknownQuestion(question_id.clone()))?;
            if question.item_key != answer.item_key {
                return Err(Refusal::ItemKeyMismatch {
                    question: question_id.clone(),
                    expected: question.item_key.clone(),
                    actual: answer.item_key,
                });
            }
            self.questions
                .retain(|question| &question.id != question_id);
        }
        if answer.approves_plan {
            self.plan_approved = true;
        }
        // The failed acceptance question has no question ID,
        // and the tool asks it only from the limit on,
        // so a planner question or a gate answer about the story leaves the count alone.
        if answer.question_id.is_none()
            && let Some(story) = self.stories.iter_mut().find(|story| {
                story.id.as_str() == answer.item_key.as_str()
                    && story.failed_acceptance_passes >= crate::next::FAILED_PASS_LIMIT
            })
        {
            story.failed_acceptance_passes = 0;
        }
        self.answers.push(answer);
        Ok(())
    }

    /// Refuses a new ID that an item of another kind already uses,
    /// so that an item key always points at exactly one item.
    fn refuse_id_of_other_kind(&self, kind: ItemKind, value: &str) -> Result<(), Refusal> {
        let used_by = if self.stories.iter().any(|story| story.id.as_str() == value) {
            Some(ItemKind::Story)
        } else if self.tasks.iter().any(|task| task.id.as_str() == value) {
            Some(ItemKind::Task)
        } else if self.requirements.iter().any(|req| req.id.as_str() == value) {
            Some(ItemKind::Requirement)
        } else {
            None
        };
        match used_by {
            Some(used_by) if used_by != kind => Err(Refusal::IdUsedByOtherKind {
                kind: kind.name(),
                value: value.to_owned(),
                used_by: used_by.name(),
            }),
            _ => Ok(()),
        }
    }

    /// Adds an increment to the increment order the first time a story names it.
    fn note_increment(&mut self, increment: &IncrementId) {
        if !self.increment_order.contains(increment) {
            self.increment_order.push(increment.clone());
        }
    }

    pub fn add_story(&mut self, new: NewStory) -> Result<(), Refusal> {
        refuse_reserved("story ID", new.id.as_str())?;
        if self.story(&new.id).is_some() {
            return Err(Refusal::DuplicateStory(new.id));
        }
        self.refuse_id_of_other_kind(ItemKind::Story, new.id.as_str())?;
        if let Some(dependency) = first_duplicate(&new.depends_on) {
            return Err(Refusal::DuplicateEntry {
                item: new.id.to_string(),
                list: "dependencies",
                value: dependency.to_string(),
            });
        }
        if let Some(dependency) = new.depends_on.iter().find(|dep| self.story(dep).is_none()) {
            return Err(Refusal::UnknownStoryDependency {
                story: new.id.clone(),
                dependency: dependency.clone(),
            });
        }
        self.note_increment(&new.increment);
        self.stories.push(Story {
            id: new.id,
            increment: Some(new.increment),
            depends_on: new.depends_on,
            placement: StoryPlacement::Active,
            acceptance: Acceptance::Pending,
            failed_acceptance_passes: 0,
            recheck_requirements: Vec::new(),
            waivers: Vec::new(),
            acceptance_test_files: Vec::new(),
        });
        Ok(())
    }

    /// Moves a story to the deferred list,
    /// and retires every task of the story that is not done,
    /// WFST-FR-00020, WFST-FR-00031, and WFST-FR-00085.
    pub fn defer_story(&mut self, id: &StoryId) -> Result<(), Refusal> {
        let story = self
            .story(id)
            .ok_or_else(|| Refusal::UnknownStory(id.clone()))?;
        if story.placement != StoryPlacement::Active {
            return Err(Refusal::StoryNotActive {
                story: id.clone(),
                placement: story.placement,
            });
        }
        self.retire_unfinished_tasks_of(id);
        let story = self.story_mut(id);
        story.placement = StoryPlacement::Deferred;
        story.increment = None;
        Ok(())
    }

    /// Brings a deferred story back into the plan, in the increment the re-plan names.
    /// The story acceptance becomes pending,
    /// because the story has not been accepted in its new increment.
    /// WFST-FR-00086 to WFST-FR-00088.
    pub fn bring_back_story(
        &mut self,
        id: &StoryId,
        increment: IncrementId,
    ) -> Result<(), Refusal> {
        let story = self
            .story(id)
            .ok_or_else(|| Refusal::UnknownStory(id.clone()))?;
        if story.placement != StoryPlacement::Deferred {
            return Err(Refusal::StoryNotDeferred {
                story: id.clone(),
                placement: story.placement,
            });
        }
        self.note_increment(&increment);
        let story = self.story_mut(id);
        story.placement = StoryPlacement::Active;
        story.increment = Some(increment);
        story.acceptance = Acceptance::Pending;
        Ok(())
    }

    /// Retires a story and every task of the story that is not done.
    /// Cleanup work for the retired story goes into tasks of an active story.
    /// WFST-FR-00033, WFST-FR-00034, and WFST-FR-00080.
    pub fn retire_story(&mut self, id: &StoryId) -> Result<(), Refusal> {
        let story = self
            .story(id)
            .ok_or_else(|| Refusal::UnknownStory(id.clone()))?;
        if story.placement == StoryPlacement::Retired {
            return Err(Refusal::StoryAlreadyRetired(id.clone()));
        }
        self.retire_unfinished_tasks_of(id);
        self.story_mut(id).placement = StoryPlacement::Retired;
        // A retired story is never done,
        // so a story that depended on it would wait forever, WFST-FR-00095.
        for story in &mut self.stories {
            story.depends_on.retain(|dependency| dependency != id);
        }
        Ok(())
    }

    /// Sets the story acceptance back to pending,
    /// for a re-plan that changed a requirement the story depends on.
    /// The re-check requirement IDs tell the next acceptance pass what to test again.
    /// WFST-FR-00082 and WFST-FR-00083.
    pub fn reopen_acceptance(
        &mut self,
        id: &StoryId,
        recheck_requirements: Vec<RequirementId>,
    ) -> Result<(), Refusal> {
        let story = self
            .story(id)
            .ok_or_else(|| Refusal::UnknownStory(id.clone()))?;
        if story.placement != StoryPlacement::Active {
            return Err(Refusal::StoryNotActive {
                story: id.clone(),
                placement: story.placement,
            });
        }
        if let Some(requirement) = first_duplicate(&recheck_requirements) {
            return Err(Refusal::DuplicateEntry {
                item: id.to_string(),
                list: "re-check requirements",
                value: requirement.to_string(),
            });
        }
        if let Some(requirement) = recheck_requirements
            .iter()
            .find(|requirement| self.requirement(requirement).is_none())
        {
            return Err(Refusal::UnknownRequirement(requirement.clone()));
        }
        let story = self.story_mut(id);
        story.acceptance = Acceptance::Pending;
        story.recheck_requirements = recheck_requirements;
        Ok(())
    }

    /// Records the result of a story acceptance pass,
    /// WFST-FR-00028, WFST-FR-00029, and WFST-FR-00092 to WFST-FR-00094.
    /// Refused unless the story is ready for acceptance, WFST-FR-00084.
    /// The test files of the pass are added to the acceptance test files of the story.
    pub fn record_acceptance(
        &mut self,
        id: &StoryId,
        result: AcceptanceResult,
        test_files: Vec<Text>,
    ) -> Result<(), Refusal> {
        let state = self
            .story_state(id)
            .ok_or_else(|| Refusal::UnknownStory(id.clone()))?;
        if state != StoryState::ReadyForAcceptance {
            return Err(Refusal::StoryNotReadyForAcceptance {
                story: id.clone(),
                state,
            });
        }
        let story = self.story_mut(id);
        match result {
            AcceptanceResult::Passed => {
                story.acceptance = Acceptance::Passed;
                story.failed_acceptance_passes = 0;
                story.recheck_requirements.clear();
            }
            AcceptanceResult::Failed => {
                story.failed_acceptance_passes = story.failed_acceptance_passes.saturating_add(1);
            }
        }
        for file in test_files {
            if !story.acceptance_test_files.contains(&file) {
                story.acceptance_test_files.push(file);
            }
        }
        Ok(())
    }

    /// The caller has already checked that the story exists.
    fn story_mut(&mut self, id: &StoryId) -> &mut Story {
        self.stories
            .iter_mut()
            .find(|story| &story.id == id)
            .expect("story existence checked by the caller")
    }

    /// Stores a requirement status, creating the requirement on first use.
    /// A superseded requirement names another, approved replacement,
    /// WFST-FR-00052 and WFST-FR-00055 to WFST-FR-00057.
    /// Only the status changes of WFST-FR-00204 are accepted.
    pub fn set_requirement_status(
        &mut self,
        id: RequirementId,
        status: RequirementStatus,
        superseded_by: Option<RequirementId>,
    ) -> Result<(), Refusal> {
        refuse_reserved("requirement ID", id.as_str())?;
        if self.requirement(&id).is_none() {
            self.refuse_id_of_other_kind(ItemKind::Requirement, id.as_str())?;
        }
        match (status, &superseded_by) {
            (RequirementStatus::Superseded, None) => {
                return Err(Refusal::ReplacementMissing { requirement: id });
            }
            (RequirementStatus::Superseded, Some(replacement)) if replacement == &id => {
                return Err(Refusal::SelfReplacement { requirement: id });
            }
            (RequirementStatus::Superseded, Some(replacement)) => {
                let replacement_status = self
                    .requirement(replacement)
                    .ok_or_else(|| Refusal::UnknownRequirement(replacement.clone()))?
                    .status;
                if replacement_status != RequirementStatus::Approved {
                    return Err(Refusal::RequirementNotApproved {
                        requirement: replacement.clone(),
                        status: replacement_status,
                    });
                }
            }
            (_, Some(_)) => {
                return Err(Refusal::ReplacementNotAllowed {
                    requirement: id,
                    status,
                });
            }
            (_, None) => {}
        }
        let from = self.requirement(&id).map(|requirement| requirement.status);
        if !RequirementStatus::can_change(from, status) {
            return Err(Refusal::RequirementTransitionNotAllowed {
                requirement: id,
                from,
                to: status,
            });
        }
        match self.requirements.iter_mut().find(|req| req.id == id) {
            Some(requirement) => {
                requirement.status = status;
                requirement.superseded_by = superseded_by;
            }
            None => self.requirements.push(Requirement {
                id,
                status,
                superseded_by,
            }),
        }
        Ok(())
    }

    /// Adds a planned task at the end of the plan order.
    /// Dependencies must already exist, so a new task can never close a dependency cycle.
    /// Refusals: WFST-FR-00017, WFST-FR-00019, WFST-FR-00022, WFST-FR-00024,
    /// WFST-FR-00051, WFST-FR-00054, and WFST-FR-00070 to WFST-FR-00072.
    pub fn add_task(&mut self, new: NewTask) -> Result<(), Refusal> {
        refuse_reserved("task ID", new.id.as_str())?;
        if self.task(&new.id).is_some() {
            return Err(Refusal::DuplicateTask(new.id));
        }
        self.refuse_id_of_other_kind(ItemKind::Task, new.id.as_str())?;
        let named = self
            .stories
            .iter()
            .any(|story| story.increment.as_ref() == Some(&new.increment));
        if !named {
            return Err(Refusal::UnnamedIncrement {
                task: new.id,
                increment: new.increment,
            });
        }
        let duplicate = first_duplicate(&new.depends_on)
            .map(|value| ("dependencies", value.to_string()))
            .or_else(|| {
                first_duplicate(&new.covers)
                    .map(|value| ("covered requirements", value.to_string()))
            })
            .or_else(|| {
                first_duplicate(&new.definition_of_done)
                    .map(|value| ("definition of done", value.to_string()))
            });
        if let Some((list, value)) = duplicate {
            return Err(Refusal::DuplicateEntry {
                item: new.id.to_string(),
                list,
                value,
            });
        }
        let story = self
            .story(&new.story)
            .ok_or_else(|| Refusal::UnknownStory(new.story.clone()))?;
        if story.placement != StoryPlacement::Active {
            return Err(Refusal::StoryNotActive {
                story: new.story.clone(),
                placement: story.placement,
            });
        }
        if let Some(dependency) = new.depends_on.iter().find(|dep| self.task(dep).is_none()) {
            return Err(Refusal::UnknownTaskDependency {
                task: new.id.clone(),
                dependency: dependency.clone(),
            });
        }
        if let Some(dependency) = new.depends_on.iter().find(|dep| {
            self.task(dep)
                .is_some_and(|task| task.state == TaskState::Retired)
        }) {
            return Err(Refusal::RetiredDependency {
                task: new.id.clone(),
                dependency: dependency.clone(),
            });
        }
        for requirement in &new.covers {
            let status = self
                .requirement(requirement)
                .ok_or_else(|| Refusal::UnknownRequirement(requirement.clone()))?
                .status;
            if status != RequirementStatus::Approved {
                return Err(Refusal::RequirementNotApproved {
                    requirement: requirement.clone(),
                    status,
                });
            }
        }
        // A new task means the story changed since its last acceptance pass,
        // WFST-FR-00081.
        self.story_mut(&new.story).acceptance = Acceptance::Pending;
        self.tasks.push(Task {
            id: new.id,
            story: new.story,
            kind: new.kind,
            increment: new.increment,
            depends_on: new.depends_on,
            definition_of_done: new.definition_of_done,
            covers: new.covers,
            state: TaskState::Planned,
            wait_reason: None,
            changed_files: Vec::new(),
            open_findings: Vec::new(),
        });
        Ok(())
    }

    /// Changes a task state under WFST-FR-00013 to WFST-FR-00016, WFST-FR-00018,
    /// and WFST-FR-00023.
    /// `wait_reason` must be given exactly when `to` is waiting.
    pub fn change_task_state(
        &mut self,
        id: &TaskId,
        to: TaskState,
        wait_reason: Option<Text>,
    ) -> Result<(), Refusal> {
        let task = self
            .task(id)
            .ok_or_else(|| Refusal::UnknownTask(id.clone()))?;
        if !task.state.can_change_to(to) {
            return Err(Refusal::TransitionNotAllowed {
                task: id.clone(),
                from: task.state,
                to,
            });
        }
        match (to, &wait_reason) {
            (TaskState::Waiting, None) => {
                return Err(Refusal::WaitReasonMissing { task: id.clone() });
            }
            (TaskState::Waiting, Some(_)) | (_, None) => {}
            (_, Some(_)) => {
                return Err(Refusal::WaitReasonNotAllowed {
                    task: id.clone(),
                    to,
                });
            }
        }
        if task.state == TaskState::Planned && to == TaskState::InProgress {
            if !self.plan_approved {
                return Err(Refusal::PlanNotApproved { task: id.clone() });
            }
            for dependency in &task.depends_on {
                // Retiring a task removes it from every dependency list,
                // so a missing dependency here means the plan itself is inconsistent.
                let state = self
                    .task(dependency)
                    .ok_or_else(|| Refusal::UnknownTask(dependency.clone()))?
                    .state;
                if state != TaskState::Done {
                    return Err(Refusal::DependencyNotDone {
                        task: id.clone(),
                        dependency: dependency.clone(),
                        state,
                    });
                }
            }
        }

        if to == TaskState::Retired {
            self.retire_task_unchecked(id);
        } else if let Some(task) = self.tasks.iter_mut().find(|task| &task.id == id) {
            task.state = to;
            task.wait_reason = wait_reason;
        }
        Ok(())
    }

    fn retire_unfinished_tasks_of(&mut self, story: &StoryId) {
        let to_retire: Vec<TaskId> = self
            .tasks
            .iter()
            .filter(|task| &task.story == story && task.state.can_change_to(TaskState::Retired))
            .map(|task| task.id.clone())
            .collect();
        for task in &to_retire {
            self.retire_task_unchecked(task);
        }
    }

    /// Changes the dependencies, definition of done, or covered requirements of a task,
    /// for a re-plan; the task must not be done or retired.
    /// A list that is given replaces the stored list; a list that is None stays as it is.
    /// The checks of `add_task` apply.
    /// A dependency that would close a cycle is refused,
    /// because an update, unlike an add, can point at a later task.
    /// The task state does not change.
    pub fn update_task(&mut self, id: &TaskId, update: TaskUpdate) -> Result<(), Refusal> {
        let task = self
            .task(id)
            .ok_or_else(|| Refusal::UnknownTask(id.clone()))?;
        if matches!(task.state, TaskState::Done | TaskState::Retired) {
            return Err(Refusal::TaskNotUpdatable {
                task: id.clone(),
                state: task.state,
            });
        }
        let duplicate = update
            .depends_on
            .as_deref()
            .and_then(first_duplicate)
            .map(|value| ("dependencies", value.to_string()))
            .or_else(|| {
                update
                    .covers
                    .as_deref()
                    .and_then(first_duplicate)
                    .map(|value| ("covered requirements", value.to_string()))
            })
            .or_else(|| {
                update
                    .definition_of_done
                    .as_deref()
                    .and_then(first_duplicate)
                    .map(|value| ("definition of done", value.to_string()))
            });
        if let Some((list, value)) = duplicate {
            return Err(Refusal::DuplicateEntry {
                item: id.to_string(),
                list,
                value,
            });
        }
        if let Some(depends_on) = &update.depends_on {
            for dependency in depends_on {
                if dependency == id {
                    return Err(Refusal::DependencyCycle {
                        task: id.clone(),
                        dependency: dependency.clone(),
                    });
                }
                let state = self
                    .task(dependency)
                    .ok_or_else(|| Refusal::UnknownTaskDependency {
                        task: id.clone(),
                        dependency: dependency.clone(),
                    })?
                    .state;
                if state == TaskState::Retired {
                    return Err(Refusal::RetiredDependency {
                        task: id.clone(),
                        dependency: dependency.clone(),
                    });
                }
                if self.task_depends_on(dependency, id) {
                    return Err(Refusal::DependencyCycle {
                        task: id.clone(),
                        dependency: dependency.clone(),
                    });
                }
            }
        }
        if let Some(covers) = &update.covers {
            for requirement in covers {
                let status = self
                    .requirement(requirement)
                    .ok_or_else(|| Refusal::UnknownRequirement(requirement.clone()))?
                    .status;
                if status != RequirementStatus::Approved {
                    return Err(Refusal::RequirementNotApproved {
                        requirement: requirement.clone(),
                        status,
                    });
                }
            }
        }
        let task = self
            .tasks
            .iter_mut()
            .find(|task| &task.id == id)
            .expect("task existence checked above");
        if let Some(depends_on) = update.depends_on {
            task.depends_on = depends_on;
        }
        if let Some(definition_of_done) = update.definition_of_done {
            task.definition_of_done = definition_of_done;
        }
        if let Some(covers) = update.covers {
            task.covers = covers;
        }
        Ok(())
    }

    /// True when `from` depends on `target`, directly or through other tasks.
    fn task_depends_on(&self, from: &TaskId, target: &TaskId) -> bool {
        let mut seen: Vec<&TaskId> = Vec::new();
        let mut stack: Vec<&TaskId> = vec![from];
        while let Some(current) = stack.pop() {
            if current == target {
                return true;
            }
            if seen.contains(&current) {
                continue;
            }
            seen.push(current);
            if let Some(task) = self.task(current) {
                stack.extend(task.depends_on.iter());
            }
        }
        false
    }

    /// Records the work of a task: each changed file with its one-line summary,
    /// replacing the summary of a path already listed,
    /// and, when given, the open findings, which replace the earlier list, WFST-FR-00009.
    pub fn record_task_work(
        &mut self,
        id: &TaskId,
        changed_files: Vec<ChangedFile>,
        open_findings: Option<Vec<Text>>,
    ) -> Result<(), Refusal> {
        let task = self
            .tasks
            .iter_mut()
            .find(|task| &task.id == id)
            .ok_or_else(|| Refusal::UnknownTask(id.clone()))?;
        for file in changed_files {
            match task
                .changed_files
                .iter_mut()
                .find(|known| known.path == file.path)
            {
                Some(known) => known.summary = file.summary,
                None => task.changed_files.push(file),
            }
        }
        if let Some(findings) = open_findings {
            task.open_findings = findings;
        }
        Ok(())
    }

    /// Retires a task and removes it from every dependency list, WFST-FR-00018.
    /// The caller has already checked that the task may be retired.
    fn retire_task_unchecked(&mut self, id: &TaskId) {
        for task in &mut self.tasks {
            if &task.id == id {
                task.state = TaskState::Retired;
                task.wait_reason = None;
            }
            task.depends_on.retain(|dependency| dependency != id);
        }
    }
}

/// The kinds of item that share one ID space, WFST-FR-00200.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ItemKind {
    Story,
    Task,
    Requirement,
}

impl ItemKind {
    fn name(self) -> &'static str {
        match self {
            Self::Story => "story",
            Self::Task => "task",
            Self::Requirement => "requirement",
        }
    }
}

/// Refuses the item key of the plan approval as a story, task, or requirement ID,
/// WFST-FR-00128.
fn refuse_reserved(kind: &'static str, value: &str) -> Result<(), Refusal> {
    if value == PLAN_KEY {
        return Err(Refusal::ReservedId {
            kind,
            value: value.to_owned(),
        });
    }
    Ok(())
}

/// Returns the first item that already appeared earlier in the list.
/// Lists are short, so the quadratic scan costs less than building a set.
fn first_duplicate<T: PartialEq>(items: &[T]) -> Option<&T> {
    items
        .iter()
        .enumerate()
        .find(|(index, item)| items[..*index].contains(item))
        .map(|(_, item)| item)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id<T: std::str::FromStr>(value: &str) -> T
    where
        T::Err: std::fmt::Debug,
    {
        value.parse().unwrap()
    }

    fn story(plan: &mut Plan, story_id: &str) {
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

    fn approve_plan(plan: &mut Plan) {
        plan.record_answer(crate::model::Answer {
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

    /// Approved plan with story Story-1 and tasks Task-1, and Task-2 depending on Task-1.
    fn approved_plan() -> Plan {
        let mut plan = Plan::default();
        story(&mut plan, "Story-1");
        plan.add_task(new_task("Task-1", "Story-1", &[])).unwrap();
        plan.add_task(new_task("Task-2", "Story-1", &["Task-1"]))
            .unwrap();
        approve_plan(&mut plan);
        plan
    }

    fn change(plan: &mut Plan, task_id: &str, to: TaskState) -> Result<(), Refusal> {
        plan.change_task_state(&id(task_id), to, None)
    }

    fn reason(text: &str) -> Option<Text> {
        Some(id(text))
    }

    /// Asserts that a refused operation left the plan unchanged.
    fn assert_refused_unchanged(
        plan: &mut Plan,
        operation: impl FnOnce(&mut Plan) -> Result<(), Refusal>,
    ) -> Refusal {
        let before = plan.clone();
        let refusal = operation(plan).unwrap_err();
        assert_eq!(*plan, before);
        refusal
    }

    #[test]
    fn plan_approval_does_not_guard_other_transitions() {
        let mut plan = Plan::default();
        story(&mut plan, "Story-1");
        plan.add_task(new_task("Task-1", "Story-1", &[])).unwrap();
        plan.change_task_state(
            &id("Task-1"),
            TaskState::Waiting,
            reason("upstream release"),
        )
        .unwrap();
        change(&mut plan, "Task-1", TaskState::Planned).unwrap();
        change(&mut plan, "Task-1", TaskState::Retired).unwrap();
    }

    #[test]
    fn waiting_needs_a_reason_and_leaving_clears_it() {
        let mut plan = approved_plan();
        let refusal =
            assert_refused_unchanged(&mut plan, |plan| change(plan, "Task-1", TaskState::Waiting));
        assert!(matches!(refusal, Refusal::WaitReasonMissing { .. }));

        plan.change_task_state(
            &id("Task-1"),
            TaskState::Waiting,
            reason("upstream release"),
        )
        .unwrap();
        assert_eq!(
            plan.task(&id("Task-1")).unwrap().wait_reason,
            reason("upstream release")
        );

        change(&mut plan, "Task-1", TaskState::Planned).unwrap();
        assert_eq!(plan.task(&id("Task-1")).unwrap().wait_reason, None);
    }

    #[test]
    fn refuses_duplicate_task() {
        let mut plan = approved_plan();
        let refusal = assert_refused_unchanged(&mut plan, |plan| {
            plan.add_task(new_task("Task-1", "Story-1", &[]))
        });
        assert_eq!(refusal, Refusal::DuplicateTask(id("Task-1")));
    }

    #[test]
    fn refuses_task_for_unknown_story() {
        let mut plan = approved_plan();
        let refusal = assert_refused_unchanged(&mut plan, |plan| {
            plan.add_task(new_task("Task-3", "Story-9", &[]))
        });
        assert_eq!(refusal, Refusal::UnknownStory(id("Story-9")));
    }

    #[test]
    fn refuses_story_dependency_on_unknown_story() {
        let mut plan = approved_plan();
        let refusal = assert_refused_unchanged(&mut plan, |plan| {
            plan.add_story(NewStory {
                id: id("Story-2"),
                increment: id("MVP"),
                depends_on: vec![id("Story-9")],
            })
        });
        assert!(matches!(refusal, Refusal::UnknownStoryDependency { .. }));
    }
}
