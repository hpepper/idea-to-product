//! The command line of `planstatemachine`.
//!
//! `run` takes the arguments and the date of today, and returns the standard output,
//! the standard error, and the exit status, so tests can run every command in process.
//! The binary only passes the real arguments and date in, and writes the outcome out.
//!
//! Exit status follows the HTTP status class, DD-010:
//! 0 done, 2 saved with a warning, 4 refused with the state unchanged, 5 system error.
//! The first line on standard error carries the full HTTP-style status.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fmt::Display;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use crate::files::{self, StoreError, Workspace};
use crate::id::{ItemKey, PLAN_KEY, RequestId, Text};
use crate::model::{
    AcceptanceResult, Answer, ChangedFile, Finding, Question, RequestRecord, RequirementStatus,
    TaskKind, TaskState,
};
use crate::next::{
    Blocker, FAILED_ACCEPTANCE_DEFAULT, FAILED_ACCEPTANCE_OPTIONS, GateLine, NextWork,
    PLAN_APPROVAL_DEFAULT, PLAN_APPROVAL_OPTIONS, PLAN_APPROVAL_QUESTION, gate_lines,
};
use crate::plan::{NewFinding, NewQuestion, NewStory, NewTask, Plan, TaskUpdate};
use crate::refusal::{Refusal, shown};
use crate::report;
use crate::store::escape_line;

pub const EXIT_DONE: u8 = 0;
pub const EXIT_SAVED_WITH_WARNING: u8 = 2;
pub const EXIT_REFUSED: u8 = 4;
pub const EXIT_SYSTEM_ERROR: u8 = 5;

pub const USAGE: &str = "usage: planstatemachine <command> [<subcommand>] --app <application directory> [--request <request ID> --by <caller>] [flags]";

/// The result of one invocation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub stdout: String,
    pub stderr: String,
    pub exit: u8,
}

/// An HTTP-style status for a command that did not finish, DD-010.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Failure {
    status: u16,
    message: String,
}

impl Failure {
    fn new(status: u16, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
        }
    }

    fn reason(&self) -> &'static str {
        match self.status {
            400 => "Bad Request",
            403 => "Forbidden",
            404 => "Not Found",
            409 => "Conflict",
            422 => "Unprocessable Content",
            _ => "Internal Server Error",
        }
    }

    fn outcome(self) -> Outcome {
        let exit = if self.status >= 500 {
            EXIT_SYSTEM_ERROR
        } else {
            EXIT_REFUSED
        };
        Outcome {
            stdout: String::new(),
            stderr: format!("{} {}: {}\n", self.status, self.reason(), self.message),
            exit,
        }
    }
}

fn bad_request(message: impl Into<String>) -> Failure {
    Failure::new(400, message)
}

/// The HTTP-style status of each refusal, DD-010.
/// The match names every kind, so a new refusal kind must be given a status.
fn refusal_status(refusal: &Refusal) -> u16 {
    match refusal {
        Refusal::InvalidIdentifier { .. }
        | Refusal::InvalidText { .. }
        | Refusal::UnknownTaskKind(_)
        | Refusal::UnknownTaskState(_)
        | Refusal::UnknownRequirementStatus(_)
        | Refusal::DuplicateEntry { .. }
        | Refusal::ReservedId { .. }
        | Refusal::ApprovalMarkerNotPlan(_)
        | Refusal::QuestionWithoutOptions(_)
        | Refusal::DefaultNotAnOption(_) => 400,
        Refusal::UnknownStory(_)
        | Refusal::UnknownTask(_)
        | Refusal::UnknownRequirement(_)
        | Refusal::UnknownStoryDependency { .. }
        | Refusal::UnknownTaskDependency { .. }
        | Refusal::UnknownQuestion(_)
        | Refusal::UnknownItem(_)
        | Refusal::UnknownFinding(_)
        | Refusal::UnnamedIncrement { .. } => 404,
        Refusal::DuplicateStory(_)
        | Refusal::DuplicateTask(_)
        | Refusal::RetiredDependency { .. }
        | Refusal::TaskNotUpdatable { .. }
        | Refusal::DependencyCycle { .. }
        | Refusal::FindingAlreadyClosed(_)
        | Refusal::FindingAlreadyOpen(_)
        | Refusal::SelfReplacement { .. }
        | Refusal::IdUsedByOtherKind { .. }
        | Refusal::DuplicateQuestion(_)
        | Refusal::ItemKeyMismatch { .. }
        | Refusal::StoryNotActive { .. }
        | Refusal::StoryAlreadyRetired(_)
        | Refusal::StoryNotDeferred { .. }
        | Refusal::StoryNotReadyForAcceptance { .. }
        | Refusal::RequirementNotApproved { .. }
        | Refusal::TransitionNotAllowed { .. }
        | Refusal::DependencyNotDone { .. }
        | Refusal::PlanNotApproved { .. }
        | Refusal::WaitReasonMissing { .. }
        | Refusal::WaitReasonNotAllowed { .. }
        | Refusal::ReplacementMissing { .. }
        | Refusal::ReplacementNotAllowed { .. }
        | Refusal::RequirementTransitionNotAllowed { .. } => 409,
    }
}

impl From<Refusal> for Failure {
    fn from(refusal: Refusal) -> Self {
        Self::new(refusal_status(&refusal), refusal.to_string())
    }
}

impl From<StoreError> for Failure {
    fn from(error: StoreError) -> Self {
        let status = match &error {
            StoreError::NoDocsDirectory(_) | StoreError::MissingFile(_) => 404,
            StoreError::SymbolicLink(_)
            | StoreError::NotRegularFile(_)
            | StoreError::DocsReplaced(_) => 403,
            StoreError::Format(_) | StoreError::ImportFormat(_) | StoreError::TooLarge(_) => 422,
            StoreError::Io { .. } | StoreError::StateSavedReportFailed(_) => 500,
        };
        Self::new(status, error.to_string())
    }
}

// Arguments.

/// How a flag takes its value.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Arity {
    /// Exactly one value, required.
    One,
    /// At most one value.
    Optional,
    /// Any number of values, each given with its own flag.
    Many,
    /// No value; the flag is present or not.
    Switch,
}

/// The command words and flag values of one invocation.
struct Parsed {
    words: Vec<String>,
    flags: BTreeMap<String, Vec<String>>,
    /// Every flag in the order given, with its value; a switch has no value.
    ordered: Vec<(String, Option<String>)>,
}

impl Parsed {
    fn parse(args: &[String]) -> Result<Self, Failure> {
        let mut words = Vec::new();
        let mut flags: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut ordered = Vec::new();
        let mut index = 0;
        while index < args.len() {
            let arg = &args[index];
            if let Some(name) = arg.strip_prefix("--") {
                if name.is_empty() {
                    return Err(bad_request("an empty flag name '--' is not allowed"));
                }
                // A switch takes no value; every other flag takes the next argument,
                // even when that argument starts with '--', so a text can start with it.
                if SWITCHES.contains(&name) {
                    flags
                        .entry(name.to_owned())
                        .or_default()
                        .push(String::new());
                    ordered.push((name.to_owned(), None));
                    index += 1;
                    continue;
                }
                let value = args
                    .get(index + 1)
                    .ok_or_else(|| bad_request(format!("flag --{} has no value", shown(name))))?;
                flags
                    .entry(name.to_owned())
                    .or_default()
                    .push(value.clone());
                ordered.push((name.to_owned(), Some(value.clone())));
                index += 2;
            } else if flags.is_empty() {
                words.push(arg.clone());
                index += 1;
            } else {
                return Err(bad_request(format!(
                    "unexpected argument '{}'; every value is given with a flag",
                    shown(arg)
                )));
            }
        }
        Ok(Self {
            words,
            flags,
            ordered,
        })
    }

    /// Checks the flags against the flags the command takes.
    fn check(&self, allowed: &[(&str, Arity)]) -> Result<(), Failure> {
        for (name, values) in &self.flags {
            let Some((_, arity)) = allowed.iter().find(|(known, _)| known == name) else {
                return Err(bad_request(format!(
                    "this command takes no flag --{}",
                    shown(name)
                )));
            };
            if values.len() > 1 && *arity != Arity::Many {
                return Err(bad_request(format!(
                    "flag --{name} is given more than once"
                )));
            }
        }
        for (name, arity) in allowed {
            if *arity == Arity::One && !self.flags.contains_key(*name) {
                return Err(bad_request(format!("flag --{name} is required")));
            }
        }
        Ok(())
    }

    fn raw(&self, name: &str) -> Option<&str> {
        self.flags
            .get(name)
            .and_then(|values| values.first())
            .map(String::as_str)
    }

    fn one<T: FromStr<Err = Refusal>>(&self, name: &str) -> Result<T, Failure> {
        let raw = self
            .raw(name)
            .ok_or_else(|| bad_request(format!("flag --{name} is required")))?;
        raw.parse().map_err(|refusal| flag_refusal(name, refusal))
    }

    fn optional<T: FromStr<Err = Refusal>>(&self, name: &str) -> Result<Option<T>, Failure> {
        self.raw(name)
            .map(|raw| raw.parse().map_err(|refusal| flag_refusal(name, refusal)))
            .transpose()
    }

    fn many<T: FromStr<Err = Refusal>>(&self, name: &str) -> Result<Vec<T>, Failure> {
        self.flags
            .get(name)
            .map(Vec::as_slice)
            .unwrap_or_default()
            .iter()
            .map(|raw| raw.parse().map_err(|refusal| flag_refusal(name, refusal)))
            .collect()
    }

    fn switch(&self, name: &str) -> bool {
        self.flags.contains_key(name)
    }
}

fn flag_refusal(name: &str, refusal: Refusal) -> Failure {
    let failure = Failure::from(refusal);
    Failure::new(
        failure.status,
        format!("flag --{name}: {}", failure.message),
    )
}

/// Flags that take no value.
const SWITCHES: [&str; 5] = [
    "approves-plan",
    "clear-findings",
    "clear-depends",
    "clear-done-when",
    "clear-covers",
];

const APP: (&str, Arity) = ("app", Arity::One);
const REQUEST: (&str, Arity) = ("request", Arity::One);
const BY: (&str, Arity) = ("by", Arity::One);

/// The callers that may change the state, DD-011.
/// The developer, tester, and reviewer only read it.
const CALLERS: [&str; 3] = ["orchestrator", "planner", "architect"];

/// Every command, in the order `help` lists them.
const COMMANDS: [&[&str]; 25] = [
    &["next"],
    &["revision"],
    &["report"],
    &["task", "show"],
    &["story", "show"],
    &["answer", "find"],
    &["question", "list"],
    &["finding", "find"],
    &["finding", "list"],
    &["story", "add"],
    &["story", "defer"],
    &["story", "retire"],
    &["story", "bring-back"],
    &["story", "reopen"],
    &["task", "add"],
    &["task", "update"],
    &["task", "state"],
    &["acceptance", "record"],
    &["question", "add"],
    &["answer", "record"],
    &["req", "status"],
    &["finding", "record"],
    &["finding", "close"],
    &["finding", "reopen"],
    &["import"],
];

/// What a flag expects, for the help text: the allowed values where they are fixed.
fn placeholder(name: &str) -> String {
    let names = |all: &[&str]| all.join("|");
    match name {
        "app" => "<application directory>".to_owned(),
        "file" => "<path>".to_owned(),
        "request" => "<request ID>".to_owned(),
        "by" => CALLERS.join("|"),
        "to" => names(&TaskState::ALL.map(TaskState::name)),
        "kind" => names(&TaskKind::ALL.map(TaskKind::name)),
        "status" => names(&RequirementStatus::ALL.map(RequirementStatus::name)),
        "result" => "passed|failed".to_owned(),
        "reason" | "text" | "question" | "answer" | "agent" | "summary" | "finding" | "option"
        | "location" | "default" | "changed-file" | "test-file" => "<text>".to_owned(),
        _ => "<ID>".to_owned(),
    }
}

fn flag_usage(name: &str, arity: Arity) -> String {
    let value = placeholder(name);
    match arity {
        Arity::One => format!("--{name} {value}"),
        Arity::Optional => format!("[--{name} {value}]"),
        Arity::Many => format!("[--{name} {value}]..."),
        Arity::Switch => format!("[--{name}]"),
    }
}

/// The usage line of one command, built from the flag table the parser uses,
/// so the help text cannot drift from the commands.
fn command_usage(words: &[&str]) -> Option<String> {
    let (_, flags) = command_flags(words)?;
    let mut line = format!("  planstatemachine {}", words.join(" "));
    for (name, arity) in flags {
        line.push(' ');
        line.push_str(&flag_usage(name, arity));
    }
    Some(line)
}

const HELP_USAGE: &str =
    "  planstatemachine help [<command>]\n  planstatemachine --help\n  planstatemachine -h";
const VERSION_USAGE: &str = "  planstatemachine version\n  planstatemachine --version";

const EXIT_HELP: &str = "Exit status:
  0  done
  2  the state was saved, but the status report was not updated (202 Accepted)
  4  refused, the state is unchanged (400, 403, 404, 409, or 422)
  5  system error (500)";

/// The help text: every command, or the one command that `words` names.
fn help_text(words: &[&str]) -> Result<String, Failure> {
    match words {
        ["help"] => return Ok(format!("{HELP_USAGE}\n")),
        ["version"] => return Ok(format!("{VERSION_USAGE}\n")),
        _ => {}
    }
    if !words.is_empty() {
        let line = command_usage(words).ok_or_else(|| {
            Failure::new(
                404,
                format!("unknown command '{}'", shown(&words.join(" "))),
            )
        })?;
        return Ok(format!("{line}\n"));
    }
    let mut text = format!("{USAGE}\n\nCommands that read the state:\n");
    let mut changing = String::from(
        "\nCommands that change the state, each with a request ID that a repeat reuses:\n",
    );
    for words in COMMANDS {
        let (changes, _) = command_flags(words).expect("every listed command has a flag table");
        let line = command_usage(words).unwrap_or_default();
        if changes {
            changing.push_str(&line);
            changing.push('\n');
        } else {
            text.push_str(&line);
            text.push('\n');
        }
    }
    text.push_str(&changing);
    text.push_str(&format!(
        "\nOther commands, which take no flags:\n{HELP_USAGE}\n{VERSION_USAGE}\n\n"
    ));
    text.push_str(EXIT_HELP);
    text.push('\n');
    Ok(text)
}

fn version_text() -> String {
    format!("Version: {}\n", env!("CARGO_PKG_VERSION"))
}

fn done(stdout: String) -> Outcome {
    Outcome {
        stdout,
        stderr: String::new(),
        exit: EXIT_DONE,
    }
}
/// The flags of each command, with `--app` and, for a change, `--request`.
fn command_flags(words: &[&str]) -> Option<(bool, Vec<(&'static str, Arity)>)> {
    use Arity::{Many, One, Optional, Switch};
    let (changes, flags): (bool, &[(&'static str, Arity)]) = match words {
        ["next"] | ["revision"] | ["report"] | ["question", "list"] | ["finding", "list"] => {
            (false, &[])
        }
        ["finding", "find"] => (false, &[("location", One), ("text", One)]),
        ["finding", "record"] => (
            true,
            &[
                ("agent", One),
                ("item", One),
                ("location", One),
                ("text", One),
            ],
        ),
        ["finding", "close"] | ["finding", "reopen"] => (true, &[("id", One), ("reason", One)]),
        ["import"] => (true, &[("file", One)]),
        ["task", "show"] | ["story", "show"] => (false, &[("id", One)]),
        ["answer", "find"] => (false, &[("item", One)]),
        ["story", "add"] => (true, &[("id", One), ("increment", One), ("depends", Many)]),
        ["story", "defer"] | ["story", "retire"] => (true, &[("id", One)]),
        ["story", "bring-back"] => (true, &[("id", One), ("increment", One)]),
        ["story", "reopen"] => (true, &[("id", One), ("recheck", Many)]),
        ["task", "add"] => (
            true,
            &[
                ("id", One),
                ("story", One),
                ("kind", One),
                ("increment", One),
                ("depends", Many),
                ("done-when", Many),
                ("covers", Many),
            ],
        ),
        ["task", "update"] => (
            true,
            &[
                ("id", One),
                ("depends", Many),
                ("clear-depends", Switch),
                ("done-when", Many),
                ("clear-done-when", Switch),
                ("covers", Many),
                ("clear-covers", Switch),
                ("changed-file", Many),
                ("summary", Many),
                ("finding", Many),
                ("clear-findings", Switch),
            ],
        ),
        ["task", "state"] => (
            true,
            &[
                ("id", One),
                ("to", One),
                ("reason", Optional),
                ("changed-file", Many),
                ("summary", Many),
                ("finding", Many),
                ("clear-findings", Switch),
            ],
        ),
        ["acceptance", "record"] => (
            true,
            &[("story", One), ("result", One), ("test-file", Many)],
        ),
        ["question", "add"] => (
            true,
            &[
                ("id", One),
                ("item", One),
                ("text", One),
                ("option", Many),
                ("default", One),
            ],
        ),
        ["answer", "record"] => (
            true,
            &[
                ("item", One),
                ("agent", One),
                ("question", One),
                ("answer", One),
                ("question-id", Optional),
                ("approves-plan", Switch),
            ],
        ),
        ["req", "status"] => (
            true,
            &[("id", One), ("status", One), ("replaced-by", Optional)],
        ),
        _ => return None,
    };
    let mut all = vec![APP];
    if changes {
        all.push(REQUEST);
        all.push(BY);
    }
    all.extend_from_slice(flags);
    Some((changes, all))
}

// Output.

/// One `key: value` item.
/// Callers pass free text through `text` first, so that the item stays on one line.
fn item(key: &str, value: impl Display) -> String {
    format!("{key}: {value}")
}

fn text(value: &str) -> String {
    escape_line(value)
}

/// One line for a question: fields separated by tabs, which no text may hold.
fn question_line(
    id: Option<&str>,
    item_key: &str,
    question: &str,
    options: &[String],
    default: &str,
    extra: Option<String>,
) -> String {
    let mut fields = vec![
        item("Question", id.unwrap_or("none")),
        item("item", item_key),
    ];
    if let Some(extra) = extra {
        fields.push(extra);
    }
    fields.push(item("text", text(question)));
    fields.extend(options.iter().map(|option| item("option", text(option))));
    fields.push(item("default", text(default)));
    fields.join("\t")
}

fn pending_question_line(question: &Question) -> String {
    let options: Vec<String> = question
        .options
        .iter()
        .map(|option| option.as_str().to_owned())
        .collect();
    question_line(
        Some(question.id.as_str()),
        question.item_key.as_str(),
        question.text.as_str(),
        &options,
        question.default.as_str(),
        None,
    )
}

/// The lines of a next work answer, WFST-FR-00100 to WFST-FR-00110.
fn next_work_lines(next: &NextWork) -> Vec<String> {
    let signal = next.signal();
    match next {
        NextWork::PendingQuestions(questions) => {
            let mut lines = vec![item(signal, "pending questions")];
            lines.extend(questions.iter().map(pending_question_line));
            lines
        }
        NextWork::PlanApproval => vec![
            item(signal, "plan approval"),
            question_line(
                None,
                PLAN_KEY,
                PLAN_APPROVAL_QUESTION,
                &PLAN_APPROVAL_OPTIONS.map(str::to_owned),
                PLAN_APPROVAL_DEFAULT,
                None,
            ),
        ],
        NextWork::FailedAcceptance {
            story,
            failed_passes,
        } => vec![
            item(signal, "failed acceptance"),
            question_line(
                None,
                story.as_str(),
                &format!(
                    "Story {story} failed acceptance {failed_passes} times. How should work continue?"
                ),
                &FAILED_ACCEPTANCE_OPTIONS.map(str::to_owned),
                FAILED_ACCEPTANCE_DEFAULT,
                Some(item("failed-passes", failed_passes)),
            ),
        ],
        NextWork::StoryAcceptance {
            story,
            recheck_requirements,
        } => {
            let mut lines = vec![item(signal, story)];
            lines.extend(recheck_requirements.iter().map(|req| item("Re-check", req)));
            lines
        }
        NextWork::HandOffToDeveloper(task) | NextWork::HandOffToTester(task) => {
            vec![item(signal, task)]
        }
        NextWork::PlanWaiting { tasks, stories } => {
            let mut lines = vec![signal.to_owned()];
            for blocked in tasks {
                let mut fields = vec![item("Blocked task", &blocked.task)];
                match &blocked.blocker {
                    Blocker::WaitReason(reason) => {
                        fields.push(item("waits", text(reason.as_str())));
                    }
                    Blocker::Dependencies(dependencies) => {
                        for (task, state) in dependencies {
                            fields.push(item("depends on", format!("{task} {state}")));
                        }
                    }
                }
                lines.push(fields.join("\t"));
            }
            for blocked in stories {
                let mut fields = vec![item("Blocked story", &blocked.story)];
                for (story, state) in &blocked.dependencies {
                    fields.push(item("depends on", format!("{story} {state}")));
                }
                lines.push(fields.join("\t"));
            }
            lines
        }
        NextWork::PlanComplete => vec![signal.to_owned()],
    }
}

fn gate_line(gate: &GateLine) -> String {
    match gate {
        GateLine::StoryDone(story) => item("Story done", story),
        GateLine::IncrementDone(increment) => item("Increment done", increment),
    }
}

fn finish(lines: Vec<String>) -> String {
    let mut output = lines.join("\n");
    output.push('\n');
    output
}

fn task_show(plan: &Plan, parsed: &Parsed) -> Result<String, Failure> {
    let id = parsed.one("id")?;
    let task = plan.task(&id).ok_or(Refusal::UnknownTask(id))?;
    let mut lines = vec![
        item("Task", &task.id),
        item("Story", &task.story),
        item("Kind", task.kind),
        item("Increment", &task.increment),
        item("State", task.state),
    ];
    if let Some(reason) = &task.wait_reason {
        lines.push(item("Wait reason", text(reason.as_str())));
    }
    lines.extend(task.depends_on.iter().map(|dep| item("Depends on", dep)));
    lines.extend(
        task.definition_of_done
            .iter()
            .map(|id| item("Done when", id)),
    );
    lines.extend(task.covers.iter().map(|id| item("Covers", id)));
    lines.extend(task.changed_files.iter().map(|file| {
        format!(
            "{}\t{}",
            item("Changed file", text(file.path.as_str())),
            item("summary", text(file.summary.as_str()))
        )
    }));
    lines.extend(
        task.open_findings
            .iter()
            .map(|finding| item("Open review finding", text(finding.as_str()))),
    );
    Ok(finish(lines))
}

fn story_show(plan: &Plan, parsed: &Parsed) -> Result<String, Failure> {
    let id = parsed.one("id")?;
    let story = plan.story(&id).ok_or(Refusal::UnknownStory(id))?;
    let state = plan
        .story_state(&story.id)
        .map_or("unknown", |state| state.name());
    let mut lines = vec![item("Story", &story.id), item("State", state)];
    lines.push(item(
        "Increment",
        story
            .increment
            .as_ref()
            .map_or("none".to_owned(), ToString::to_string),
    ));
    lines.extend(story.depends_on.iter().map(|dep| item("Depends on", dep)));
    lines.push(item(
        "Acceptance",
        match story.acceptance {
            crate::model::Acceptance::Pending => "pending",
            crate::model::Acceptance::Passed => "passed",
        },
    ));
    lines.push(item(
        "Failed acceptance passes",
        story.failed_acceptance_passes,
    ));
    lines.extend(
        story
            .recheck_requirements
            .iter()
            .map(|req| item("Re-check", req)),
    );
    lines.extend(
        story
            .waivers
            .iter()
            .map(|waiver| item("Waiver", text(waiver.as_str()))),
    );
    lines.extend(
        story
            .acceptance_test_files
            .iter()
            .map(|file| item("Acceptance test file", text(file.as_str()))),
    );
    for task in plan.tasks_in_plan_order() {
        if task.story == story.id {
            lines.push(format!(
                "{}\t{}",
                item("Task", &task.id),
                item("state", task.state)
            ));
        }
    }
    Ok(finish(lines))
}

fn answer_find(plan: &Plan, parsed: &Parsed) -> Result<String, Failure> {
    let key: ItemKey = parsed.one("item")?;
    let lines: Vec<String> = plan
        .answers_for(&key)
        .into_iter()
        .map(|answer| {
            let mut fields = vec![
                item("Answer", text(answer.date.as_str())),
                item("agent", text(answer.agent.as_str())),
            ];
            if let Some(id) = &answer.question_id {
                fields.push(item("question-id", id));
            }
            if answer.approves_plan {
                fields.push(item("approves-plan", "yes"));
            }
            fields.push(item("question", text(answer.question.as_str())));
            fields.push(item("text", text(answer.answer.as_str())));
            fields.join("\t")
        })
        .collect();
    if lines.is_empty() {
        return Ok(finish(vec![item("Answers", "none")]));
    }
    Ok(finish(lines))
}

/// One line for a finding: its ID, then tab-separated fields.
/// `recorded` tells a `finding record` caller whether the finding is new.
fn finding_line(finding: &Finding, recorded: Option<&str>) -> String {
    let mut fields = vec![
        item("Finding", &finding.id),
        item(
            "status",
            if finding.closed.is_some() {
                "closed"
            } else {
                "open"
            },
        ),
    ];
    if let Some(recorded) = recorded {
        fields.push(item("recorded", recorded));
    }
    fields.extend([
        item("item", &finding.item_key),
        item("location", text(finding.location.as_str())),
        item("agent", text(finding.agent.as_str())),
        item("date", text(finding.date.as_str())),
        item("text", text(finding.text.as_str())),
    ]);
    if let Some(reason) = &finding.closed {
        fields.push(item("reason", text(reason.as_str())));
    }
    if let Some(reason) = &finding.reopened {
        fields.push(item("reopened", text(reason.as_str())));
    }
    fields.join("\t")
}

fn finding_list(plan: &Plan) -> String {
    if plan.findings().is_empty() {
        return finish(vec![item("Findings", "none")]);
    }
    finish(
        plan.findings()
            .iter()
            .map(|finding| finding_line(finding, None))
            .collect(),
    )
}

fn question_list(plan: &Plan) -> String {
    if plan.questions().is_empty() {
        return finish(vec![item("Questions", "none")]);
    }
    finish(plan.questions().iter().map(pending_question_line).collect())
}

// Commands.

/// A list that replaces a stored list:
/// the repeated flag, an empty list for the clear switch,
/// or None when neither is given, so the stored list stays as it is.
fn replacement<T: FromStr<Err = Refusal>>(
    parsed: &Parsed,
    list: &str,
    clear: &str,
) -> Result<Option<Vec<T>>, Failure> {
    match (parsed.flags.contains_key(list), parsed.switch(clear)) {
        (true, true) => Err(bad_request(format!(
            "--{list} and --{clear} cannot be given together"
        ))),
        (true, false) => parsed.many(list).map(Some),
        (false, true) => Ok(Some(Vec::new())),
        (false, false) => Ok(None),
    }
}

/// The task work that `task state` and `task update` take:
/// changed files paired with their summaries, and open findings, given or cleared.
fn task_work(parsed: &Parsed) -> Result<(Vec<ChangedFile>, Option<Vec<Text>>), Failure> {
    let paths: Vec<Text> = parsed.many("changed-file")?;
    let summaries: Vec<Text> = parsed.many("summary")?;
    if paths.len() != summaries.len() {
        return Err(bad_request(
            "every --changed-file needs one --summary, in the same order",
        ));
    }
    if let Some(path) = paths
        .iter()
        .enumerate()
        .find(|(index, path)| paths[..*index].contains(path))
        .map(|(_, path)| path)
    {
        return Err(bad_request(format!(
            "--changed-file {} is given more than once",
            shown(path.as_str())
        )));
    }
    let findings = replacement(parsed, "finding", "clear-findings")?;
    let changed = paths
        .into_iter()
        .zip(summaries)
        .map(|(path, summary)| ChangedFile { path, summary })
        .collect();
    Ok((changed, findings))
}

/// Applies one state-changing command to the plan.
/// Returns a line to write before the gate lines,
/// for a command that has a result of its own.
fn apply(
    plan: &mut Plan,
    words: &[&str],
    parsed: &Parsed,
    today: &str,
) -> Result<Option<String>, Failure> {
    match words {
        ["finding", "record"] => {
            let date = today
                .parse()
                .map_err(|_| Failure::new(500, "the date of today is not valid text"))?;
            let (id, new) = plan.record_finding(
                NewFinding {
                    agent: parsed.one("agent")?,
                    item_key: parsed.one("item")?,
                    location: parsed.one("location")?,
                    text: parsed.one("text")?,
                },
                date,
            )?;
            let finding = plan
                .findings()
                .iter()
                .find(|finding| finding.id == id)
                .expect("the finding was just recorded or found");
            return Ok(Some(finding_line(
                finding,
                Some(if new { "new" } else { "already recorded" }),
            )));
        }
        ["finding", "close"] => {
            let id = parsed.one("id")?;
            plan.close_finding(&id, parsed.one("reason")?)?;
            let finding = plan
                .findings()
                .iter()
                .find(|finding| finding.id == id)
                .expect("the finding was just closed");
            return Ok(Some(finding_line(finding, None)));
        }
        ["import"] => {
            // Migration fills an empty plan only, so it never mixes with recorded work.
            if *plan != Plan::default() {
                return Err(Failure::new(
                    409,
                    "import needs an empty plan, and this application already has one",
                ));
            }
            let path = match parsed.raw("file") {
                Some(path) if !path.is_empty() => PathBuf::from(path),
                _ => return Err(bad_request("flag --file needs a non-empty path")),
            };
            // The path goes into the request log, so it must pass the log's own rules.
            if crate::id::has_hidden_characters(&path.to_string_lossy()) {
                return Err(bad_request(format!(
                    "flag --file: the path '{}' holds a control or invisible character",
                    shown(&path.to_string_lossy())
                )));
            }
            *plan = files::read_import(&path)?;
            return Ok(Some(format!(
                "Imported: {} stories, {} tasks, {} requirements, {} answers, {} questions, {} findings",
                plan.stories().len(),
                plan.tasks().len(),
                plan.requirements().len(),
                plan.answers().len(),
                plan.questions().len(),
                plan.findings().len()
            )));
        }
        ["finding", "reopen"] => {
            let id = parsed.one("id")?;
            plan.reopen_finding(&id, parsed.one("reason")?)?;
            let finding = plan
                .findings()
                .iter()
                .find(|finding| finding.id == id)
                .expect("the finding was just reopened");
            return Ok(Some(finding_line(finding, None)));
        }
        _ => {}
    }
    match words {
        ["story", "add"] => plan.add_story(NewStory {
            id: parsed.one("id")?,
            increment: parsed.one("increment")?,
            depends_on: parsed.many("depends")?,
        })?,
        ["story", "defer"] => plan.defer_story(&parsed.one("id")?)?,
        ["story", "retire"] => plan.retire_story(&parsed.one("id")?)?,
        ["story", "bring-back"] => {
            plan.bring_back_story(&parsed.one("id")?, parsed.one("increment")?)?;
        }
        ["story", "reopen"] => {
            plan.reopen_acceptance(&parsed.one("id")?, parsed.many("recheck")?)?
        }
        ["task", "add"] => plan.add_task(NewTask {
            id: parsed.one("id")?,
            story: parsed.one("story")?,
            kind: parsed.one::<TaskKind>("kind")?,
            increment: parsed.one("increment")?,
            depends_on: parsed.many("depends")?,
            definition_of_done: parsed.many("done-when")?,
            covers: parsed.many("covers")?,
        })?,
        ["task", "update"] => {
            let id = parsed.one("id")?;
            let update = TaskUpdate {
                depends_on: replacement(parsed, "depends", "clear-depends")?,
                definition_of_done: replacement(parsed, "done-when", "clear-done-when")?,
                covers: replacement(parsed, "covers", "clear-covers")?,
            };
            let (changed, findings) = task_work(parsed)?;
            if update.depends_on.is_none()
                && update.definition_of_done.is_none()
                && update.covers.is_none()
                && changed.is_empty()
                && findings.is_none()
            {
                return Err(bad_request(
                    "task update needs at least one list to replace or clear, or task work",
                ));
            }
            // The update refuses a done or retired task,
            // so task work is never recorded on one either.
            plan.update_task(&id, update)?;
            plan.record_task_work(&id, changed, findings)?;
        }
        ["task", "state"] => {
            let id = parsed.one("id")?;
            let (changed, findings) = task_work(parsed)?;
            plan.change_task_state(
                &id,
                parsed.one::<TaskState>("to")?,
                parsed.optional::<Text>("reason")?,
            )?;
            plan.record_task_work(&id, changed, findings)?;
        }
        ["acceptance", "record"] => {
            let result = match parsed.raw("result") {
                Some("passed") => AcceptanceResult::Passed,
                Some("failed") => AcceptanceResult::Failed,
                other => {
                    return Err(bad_request(format!(
                        "flag --result: '{}' is not passed or failed",
                        shown(other.unwrap_or_default())
                    )));
                }
            };
            plan.record_acceptance(&parsed.one("story")?, result, parsed.many("test-file")?)?;
        }
        ["question", "add"] => plan.add_question(NewQuestion {
            id: parsed.one("id")?,
            item_key: parsed.one("item")?,
            text: parsed.one("text")?,
            options: parsed.many("option")?,
            default: parsed.one("default")?,
        })?,
        ["answer", "record"] => plan.record_answer(Answer {
            date: today
                .parse()
                .map_err(|_| Failure::new(500, "the date of today is not valid text"))?,
            agent: parsed.one("agent")?,
            question: parsed.one("question")?,
            answer: parsed.one("answer")?,
            item_key: parsed.one("item")?,
            question_id: parsed.optional("question-id")?,
            approves_plan: parsed.switch("approves-plan"),
        })?,
        ["req", "status"] => plan.set_requirement_status(
            parsed.one("id")?,
            parsed.one::<RequirementStatus>("status")?,
            parsed.optional("replaced-by")?,
        )?,
        _ => return Err(bad_request("unknown command")),
    }
    Ok(None)
}

/// The normalized command that the request log stores, WFST-AR-00049:
/// the command words and every flag in the order given, without `--app` and its value.
/// It is built from the parsed flags, not by scanning the raw arguments,
/// so a value that looks like a flag, such as an answer `--app`,
/// stays part of the command.
fn logged_command(parsed: &Parsed) -> Vec<String> {
    let mut logged = parsed.words.clone();
    for (name, value) in &parsed.ordered {
        if name == "app" {
            continue;
        }
        logged.push(format!("--{name}"));
        logged.extend(value.iter().cloned());
    }
    logged
}

fn read_only(words: &[&str], parsed: &Parsed, app: &Path) -> Result<String, Failure> {
    let plan = Workspace::for_reading(app)?.load()?;
    match words {
        ["next"] => Ok(finish(next_work_lines(&plan.next_work()))),
        ["revision"] => Ok(finish(vec![item("Revision", plan.revision())])),
        ["report"] => Ok(report::write(&plan)),
        ["task", "show"] => task_show(&plan, parsed),
        ["story", "show"] => story_show(&plan, parsed),
        ["answer", "find"] => answer_find(&plan, parsed),
        ["question", "list"] => Ok(question_list(&plan)),
        ["finding", "find"] => {
            let found = plan.find_finding(&parsed.one("location")?, &parsed.one("text")?);
            Ok(finish(vec![match found {
                Some(finding) => finding_line(finding, None),
                None => item("Finding", "none"),
            }]))
        }
        ["finding", "list"] => Ok(finding_list(&plan)),
        _ => Err(bad_request("unknown command")),
    }
}

/// The request ID and the logged command of a change, checked without any file,
/// so that both count as argument shape, WFST-AR-00118.
fn change_request(parsed: &Parsed) -> Result<(RequestId, Vec<String>), Failure> {
    let request: RequestId = parsed.one("request")?;
    let command = logged_command(parsed);
    // A command never saves a state file that its own reader would refuse,
    // so every logged argument must pass the rules of the request log.
    if let Some(problem) = command
        .iter()
        .find_map(|argument| crate::id::check_logged(argument).err())
    {
        return Err(bad_request(format!(
            "an argument cannot be logged: {problem}"
        )));
    }
    Ok((request, command))
}

fn change(
    words: &[&str],
    parsed: &Parsed,
    (request, command): (RequestId, Vec<String>),
    app: &Path,
    today: &str,
) -> Result<Outcome, Failure> {
    let workspace = Workspace::for_change(app)?;
    let mut plan = workspace.load()?;
    if let Some(earlier) = plan.request(&request) {
        if earlier.command == command {
            let output = earlier.output.clone();
            // The first run may have saved the state but failed to write the report,
            // so a repeat writes both files again; the state file stays byte-identical.
            return finish_save(&workspace, &plan, output);
        }
        return Err(Failure::new(
            409,
            format!("request ID {request} was already used for a different command"),
        ));
    }
    let before = plan.clone();
    let lead = apply(&mut plan, words, parsed, today)?;
    let mut lines: Vec<String> = lead.into_iter().collect();
    // An import brings in finished work without finishing it now, so it raises no gates.
    if words != ["import"] {
        lines.extend(gate_lines(&before, &plan).iter().map(gate_line));
    }
    lines.extend(next_work_lines(&plan.next_work()));
    let output = finish(lines);
    plan.record_request(RequestRecord {
        id: request,
        command,
        output: output.clone(),
    });
    finish_save(&workspace, &plan, output)
}

/// Saves the plan and turns the result into the outcome of a change.
fn finish_save(workspace: &Workspace, plan: &Plan, output: String) -> Result<Outcome, Failure> {
    match workspace.save(plan) {
        Ok(()) => Ok(Outcome {
            stdout: output,
            stderr: String::new(),
            exit: EXIT_DONE,
        }),
        Err(error @ StoreError::StateSavedReportFailed(_)) => Ok(Outcome {
            stdout: output,
            stderr: format!("202 Accepted: {error}\n"),
            exit: EXIT_SAVED_WITH_WARNING,
        }),
        Err(error) => Err(error.into()),
    }
}

/// Runs one invocation.
/// `args` excludes the program name; `today` is the date of today, `YYYY-MM-DD`, in UTC.
pub fn run(args: &[OsString], today: &str) -> Outcome {
    match run_checked(args, today) {
        Ok(outcome) => outcome,
        Err(failure) => failure.outcome(),
    }
}

fn run_checked(args: &[OsString], today: &str) -> Result<Outcome, Failure> {
    let args: Vec<String> = args
        .iter()
        .map(|arg| {
            arg.to_str().map(str::to_owned).ok_or_else(|| {
                bad_request(format!(
                    "argument '{}' is not valid UTF-8",
                    shown(&arg.to_string_lossy())
                ))
            })
        })
        .collect::<Result<_, _>>()?;
    if args.is_empty() {
        return Err(bad_request(format!("{USAGE}; see planstatemachine help")));
    }
    match args.as_slice() {
        [only] if only == "--help" || only == "-h" => return Ok(done(help_text(&[])?)),
        [only] if only == "--version" => return Ok(done(version_text())),
        _ => {}
    }
    let parsed = Parsed::parse(&args)?;
    let words: Vec<&str> = parsed.words.iter().map(String::as_str).collect();
    if let Some(&first) = words.first()
        && (first == "help" || first == "version")
    {
        if !parsed.flags.is_empty() {
            return Err(bad_request(format!("{first} takes no flags")));
        }
        return Ok(done(match first {
            "help" => help_text(&words[1..])?,
            _ if words.len() == 1 => version_text(),
            _ => return Err(bad_request("version takes no further words")),
        }));
    }
    // Only listed commands are accepted, so `help` lists every command the parser takes,
    // WFST-AR-00080.
    let listed = COMMANDS.contains(&words.as_slice());
    let (changes, allowed) = command_flags(&words).filter(|_| listed).ok_or_else(|| {
        bad_request(format!(
            "unknown command '{}'; {USAGE}",
            shown(&parsed.words.join(" "))
        ))
    })?;
    if !changes && parsed.flags.contains_key("request") {
        return Err(bad_request(
            "a read-only command takes no request ID; --request is not allowed",
        ));
    }
    if changes && !parsed.flags.contains_key("request") {
        return Err(bad_request(
            "a command that changes the state needs a request ID: --request is required",
        ));
    }
    parsed.check(&allowed)?;
    // An empty path would name the current directory,
    // so a caller that passes an unset variable would change another application.
    let app = match parsed.raw("app") {
        Some(app) if !app.is_empty() => PathBuf::from(app),
        _ => {
            return Err(bad_request(
                "flag --app needs a non-empty application directory",
            ));
        }
    };
    // Every argument shape error is a 400 before the caller check,
    // and the caller check comes before any file, value, or item, WFST-AR-00118.
    // The caller check makes an accidental change from a read-only agent fail;
    // the guard hooks and the agent prompts are the main control, DD-011.
    let caller = parsed.raw("by").unwrap_or_default();
    let request = if changes {
        if caller.trim().is_empty() {
            return Err(bad_request("flag --by needs a caller"));
        }
        Some(change_request(&parsed)?)
    } else {
        None
    };
    if changes && !CALLERS.contains(&caller) {
        return Err(Failure::new(
            403,
            format!(
                "caller '{}' may not change the state; --by must be one of {}",
                shown(caller),
                CALLERS.join(", ")
            ),
        ));
    }
    if let Some(request) = request {
        change(&words, &parsed, request, &app, today)
    } else {
        Ok(Outcome {
            stdout: read_only(&words, &parsed, &app)?,
            stderr: String::new(),
            exit: EXIT_DONE,
        })
    }
}

/// Today's date in UTC as `YYYY-MM-DD`, from the system clock.
/// The conversion from days to a civil date follows Howard Hinnant's `civil_from_days`,
/// <https://howardhinnant.github.io/date_algorithms.html#civil_from_days>.
pub fn today_utc() -> String {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    let days = i64::try_from(seconds / 86_400).unwrap_or(0);
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `COMMANDS` and `command_flags` are two lists;
    /// every listed command must have a flag table, so `help` and the parser agree.
    #[test]
    fn every_listed_command_has_a_flag_table() {
        for words in COMMANDS {
            assert!(command_flags(words).is_some(), "{words:?}");
        }
    }

    #[test]
    fn today_is_a_plausible_date() {
        let today = today_utc();
        assert_eq!(today.len(), 10, "{today}");
        assert!(today.as_str() >= "2026-01-01", "{today}");
    }
}
