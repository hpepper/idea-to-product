//! The state file format, DD-001 in `devtools/docs/DESIGN.md`.
//!
//! The first line is `planstatemachine-state 1`.
//! Each further line is one record: a record type, then `key=value` fields,
//! separated by tab characters.
//! A value escapes backslash as `\\`, tab as `\t`, line feed as `\n`, and comma as `\,`.
//! A list value separates its items with unescaped commas.
//!
//! Records follow the order the items were added, so that a reload keeps plan order:
//! increments, requirements, stories, tasks, questions, answers.
//! Every value is checked again when the file is read,
//! and every structure a command cannot build is refused,
//! WFST-AR-00019, WFST-AR-00041, and WFST-AR-00048.
//! A state the commands can reach over time stays valid,
//! for example a replacement requirement that was itself superseded later.

use std::collections::HashSet;
use std::fmt;
use std::str::FromStr;

use crate::id::{AnswerText, CriterionId, PLAN_KEY, RequirementId, StoryId, TaskId, Text};
use crate::model::{
    Acceptance, Answer, ChangedFile, Finding, Question, RequestRecord, Requirement,
    RequirementStatus, Story, StoryPlacement, Task, TaskKind, TaskState,
};
use crate::plan::{Plan, PlanParts};

pub const HEADER: &str = "planstatemachine-state 1";

/// Why a state file cannot be read, with the 1-based line number of the problem.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormatError {
    pub line: usize,
    pub problem: String,
}

impl fmt::Display for FormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "state file line {}: {}", self.line, self.problem)
    }
}

impl std::error::Error for FormatError {}

fn error(line: usize, problem: impl Into<String>) -> FormatError {
    FormatError {
        line,
        problem: problem.into(),
    }
}

// Writing.

fn escape(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for c in value.chars() {
        match c {
            '\\' => escaped.push_str("\\\\"),
            '\t' => escaped.push_str("\\t"),
            '\n' => escaped.push_str("\\n"),
            ',' => escaped.push_str("\\,"),
            _ => escaped.push(c),
        }
    }
    escaped
}

/// Escapes the backslashes and line feeds of a text the way the state file does,
/// so that the text fits on one line of the status report, WFST-AR-00038.
/// Commas stay as they are, because the report has no lists to separate.
pub fn escape_line(value: &str) -> String {
    value.replace('\\', "\\\\").replace('\n', "\\n")
}

fn list<T: fmt::Display>(items: &[T]) -> String {
    items
        .iter()
        .map(|item| escape(&item.to_string()))
        .collect::<Vec<_>>()
        .join(",")
}

fn optional<T: fmt::Display>(item: Option<&T>) -> String {
    item.map(|item| escape(&item.to_string()))
        .unwrap_or_default()
}

fn record(kind: &str, fields: &[(&str, String)]) -> String {
    let mut line = kind.to_owned();
    for (key, value) in fields {
        line.push('\t');
        line.push_str(key);
        line.push('=');
        line.push_str(value);
    }
    line.push('\n');
    line
}

fn placement_name(placement: StoryPlacement) -> &'static str {
    match placement {
        StoryPlacement::Active => "active",
        StoryPlacement::Deferred => "deferred",
        StoryPlacement::Retired => "retired",
    }
}

fn acceptance_name(acceptance: Acceptance) -> &'static str {
    match acceptance {
        Acceptance::Pending => "pending",
        Acceptance::Passed => "passed",
    }
}

/// The complete state file text of a plan.
/// Writing the same plan always gives the same text.
pub fn write(plan: &Plan) -> String {
    let parts = plan.to_parts();
    let mut text = format!("{HEADER}\n");
    for increment in &parts.increment_order {
        text.push_str(&record("increment", &[("id", escape(increment.as_str()))]));
    }
    for req in &parts.requirements {
        text.push_str(&record(
            "requirement",
            &[
                ("id", escape(req.id.as_str())),
                ("status", req.status.name().to_owned()),
                ("replaced-by", optional(req.superseded_by.as_ref())),
            ],
        ));
    }
    for story in &parts.stories {
        text.push_str(&record(
            "story",
            &[
                ("id", escape(story.id.as_str())),
                ("increment", optional(story.increment.as_ref())),
                ("depends", list(&story.depends_on)),
                ("placement", placement_name(story.placement).to_owned()),
                ("acceptance", acceptance_name(story.acceptance).to_owned()),
                ("failed", story.failed_acceptance_passes.to_string()),
                ("recheck", list(&story.recheck_requirements)),
                ("waivers", list(&story.waivers)),
                ("test-files", list(&story.acceptance_test_files)),
            ],
        ));
    }
    for task in &parts.tasks {
        let paths: Vec<&Text> = task.changed_files.iter().map(|file| &file.path).collect();
        let summaries: Vec<&Text> = task
            .changed_files
            .iter()
            .map(|file| &file.summary)
            .collect();
        text.push_str(&record(
            "task",
            &[
                ("id", escape(task.id.as_str())),
                ("story", escape(task.story.as_str())),
                ("kind", task.kind.name().to_owned()),
                ("increment", escape(task.increment.as_str())),
                ("depends", list(&task.depends_on)),
                ("done-when", list(&task.definition_of_done)),
                ("covers", list(&task.covers)),
                ("state", task.state.name().to_owned()),
                ("wait", optional(task.wait_reason.as_ref())),
                ("changed-files", list(&paths)),
                ("changed-summaries", list(&summaries)),
                ("findings", list(&task.open_findings)),
            ],
        ));
    }
    for question in &parts.questions {
        text.push_str(&record(
            "question",
            &[
                ("id", escape(question.id.as_str())),
                ("item", escape(question.item_key.as_str())),
                ("text", escape(question.text.as_str())),
                ("options", list(&question.options)),
                ("default", escape(question.default.as_str())),
            ],
        ));
    }
    for answer in &parts.answers {
        text.push_str(&record(
            "answer",
            &[
                ("date", escape(answer.date.as_str())),
                ("agent", escape(answer.agent.as_str())),
                ("item", escape(answer.item_key.as_str())),
                ("question-id", optional(answer.question_id.as_ref())),
                (
                    "approves",
                    if answer.approves_plan { "yes" } else { "no" }.to_owned(),
                ),
                ("question", escape(answer.question.as_str())),
                ("text", escape(answer.answer.as_str())),
            ],
        ));
    }
    for finding in &parts.findings {
        text.push_str(&record(
            "finding",
            &[
                ("id", escape(finding.id.as_str())),
                ("date", escape(finding.date.as_str())),
                ("agent", escape(finding.agent.as_str())),
                ("item", escape(finding.item_key.as_str())),
                ("location", escape(finding.location.as_str())),
                (
                    "status",
                    if finding.closed.is_some() {
                        "closed"
                    } else {
                        "open"
                    }
                    .to_owned(),
                ),
                ("reason", optional(finding.closed.as_ref())),
                ("reopened", optional(finding.reopened.as_ref())),
                ("text", escape(finding.text.as_str())),
            ],
        ));
    }
    for request in &parts.requests {
        text.push_str(&record(
            "request",
            &[
                ("id", escape(request.id.as_str())),
                ("command", list(&request.command)),
                ("output", escape(&request.output)),
            ],
        ));
    }
    text
}

// Reading.

/// Splits a raw field value at unescaped commas and removes the escapes of each item.
fn unescape_items(raw: &str, line: usize, key: &str) -> Result<Vec<String>, FormatError> {
    let mut items = Vec::new();
    let mut current = String::new();
    let mut chars = raw.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some('\\') => current.push('\\'),
                Some('t') => current.push('\t'),
                Some('n') => current.push('\n'),
                Some(',') => current.push(','),
                _ => return Err(error(line, format!("field {key} holds an unknown escape"))),
            },
            ',' => items.push(std::mem::take(&mut current)),
            _ => current.push(c),
        }
    }
    items.push(current);
    Ok(items)
}

/// The fields of one record, which must be exactly the expected keys.
struct Fields<'a> {
    line: usize,
    values: Vec<(&'a str, &'a str)>,
}

impl<'a> Fields<'a> {
    /// In lenient mode, for an import, a missing field counts as empty, WFST-FR-00181.
    fn parse(
        lenient: bool,
        line: usize,
        parts: &[&'a str],
        expected: &[&str],
    ) -> Result<Self, FormatError> {
        let mut values = Vec::new();
        for part in parts {
            let (key, value) = part
                .split_once('=')
                .ok_or_else(|| error(line, format!("field '{}' has no '='", shown(part))))?;
            if !expected.contains(&key) {
                return Err(error(line, format!("unknown field '{}'", shown(key))));
            }
            if values.iter().any(|(seen, _)| *seen == key) {
                return Err(error(line, format!("field {key} appears twice")));
            }
            values.push((key, value));
        }
        if let Some(missing) = expected
            .iter()
            .find(|key| !values.iter().any(|(seen, _)| seen == *key))
            .filter(|_| !lenient)
        {
            return Err(error(line, format!("field {missing} is missing")));
        }
        Ok(Self { line, values })
    }

    fn raw(&self, key: &str) -> &'a str {
        self.values
            .iter()
            .find(|(seen, _)| *seen == key)
            .map(|(_, value)| *value)
            .unwrap_or_default()
    }

    fn one<T: FromStr>(&self, key: &str) -> Result<T, FormatError>
    where
        T::Err: fmt::Display,
    {
        let items = unescape_items(self.raw(key), self.line, key)?;
        let [item] = items.as_slice() else {
            return Err(error(
                self.line,
                format!("field {key} holds more than one value"),
            ));
        };
        item.parse()
            .map_err(|refusal| error(self.line, format!("field {key}: {refusal}")))
    }

    fn optional<T: FromStr>(&self, key: &str) -> Result<Option<T>, FormatError>
    where
        T::Err: fmt::Display,
    {
        if self.raw(key).is_empty() {
            Ok(None)
        } else {
            self.one(key).map(Some)
        }
    }

    fn list<T: FromStr>(&self, key: &str) -> Result<Vec<T>, FormatError>
    where
        T::Err: fmt::Display,
    {
        if self.raw(key).is_empty() {
            return Ok(Vec::new());
        }
        unescape_items(self.raw(key), self.line, key)?
            .iter()
            .map(|item| {
                item.parse()
                    .map_err(|refusal| error(self.line, format!("field {key}: {refusal}")))
            })
            .collect()
    }

    /// A date must be a real calendar date written as `YYYY-MM-DD`.
    fn date(&self, key: &str) -> Result<Text, FormatError> {
        let value: Text = self.one(key)?;
        if !is_calendar_date(value.as_str()) {
            return Err(error(
                self.line,
                format!("field {key} is not a calendar date written as YYYY-MM-DD"),
            ));
        }
        Ok(value)
    }

    /// Answer text keeps its own type, because only answer text may hold line feeds.
    fn answer_text(&self, key: &str) -> Result<AnswerText, FormatError> {
        self.one(key)
    }

    fn choice<T: Copy>(&self, key: &str, choices: &[(&str, T)]) -> Result<T, FormatError> {
        let raw = self.raw(key);
        choices
            .iter()
            .find(|(name, _)| *name == raw)
            .map(|(_, value)| *value)
            .ok_or_else(|| {
                error(
                    self.line,
                    format!("field {key} has unknown value '{}'", shown(raw)),
                )
            })
    }
}

/// True for a real calendar date written as `YYYY-MM-DD`, leap years included.
fn is_calendar_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    let digits = |range: std::ops::Range<usize>| bytes[range].iter().all(u8::is_ascii_digit);
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    if !(digits(0..4) && digits(5..7) && digits(8..10)) {
        return false;
    }
    let number = |range: std::ops::Range<usize>| value[range].parse::<u32>().unwrap_or(0);
    let (year, month, day) = (number(0..4), number(5..7), number(8..10));
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let days_in_month = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=days_in_month).contains(&day)
}

fn shown(value: &str) -> String {
    crate::refusal::shown(value)
}

/// Reads a state file text into a plan, refusing any malformed or inconsistent content.
pub fn read(text: &str) -> Result<Plan, FormatError> {
    read_with(text, false)
}

/// Reads migration input, WFST-FR-00180 and WFST-FR-00181:
/// the state file format with fields in any order and empty fields left out.
/// Every value rule and consistency check of `read` applies,
/// but not the exact-form check,
/// and request log records are refused, because an import starts a fresh request log.
pub fn read_import(text: &str) -> Result<Plan, FormatError> {
    read_with(text, true)
}

fn read_with(text: &str, lenient: bool) -> Result<Plan, FormatError> {
    let mut lines = text.split_inclusive('\n').enumerate();
    match lines.next() {
        Some((_, line)) if line == format!("{HEADER}\n") => {}
        _ => return Err(error(1, format!("first line must be '{HEADER}'"))),
    }
    let mut parts = PlanParts::default();
    let mut lines_of = Lines::default();
    // Records must come in the fixed order of the record types.
    let order = [
        "increment",
        "requirement",
        "story",
        "task",
        "question",
        "answer",
        "finding",
        "request",
    ];
    let mut last_rank = 0;
    for (index, raw_line) in lines {
        let line = index + 1;
        let Some(content) = raw_line.strip_suffix('\n') else {
            return Err(error(line, "the last line has no line feed"));
        };
        let mut fields = content.split('\t');
        let kind = fields.next().unwrap_or_default();
        let fields: Vec<&str> = fields.collect();
        let rank = order
            .iter()
            .position(|known| *known == kind)
            .ok_or_else(|| error(line, format!("unknown record type '{}'", shown(kind))))?;
        if rank < last_rank {
            return Err(error(
                line,
                format!(
                    "a {kind} record must come before the {} records",
                    order[last_rank]
                ),
            ));
        }
        last_rank = rank;
        match kind {
            "increment" => {
                let f = Fields::parse(lenient, line, &fields, &["id"])?;
                parts.increment_order.push(f.one("id")?);
                lines_of.increments.push(line);
            }
            "requirement" => {
                let f = Fields::parse(lenient, line, &fields, &["id", "status", "replaced-by"])?;
                parts.requirements.push(Requirement {
                    id: f.one("id")?,
                    status: f.one::<RequirementStatus>("status")?,
                    superseded_by: f.optional("replaced-by")?,
                });
                lines_of.requirements.push(line);
            }
            "story" => {
                let f = Fields::parse(
                    lenient,
                    line,
                    &fields,
                    &[
                        "id",
                        "increment",
                        "depends",
                        "placement",
                        "acceptance",
                        "failed",
                        "recheck",
                        "waivers",
                        "test-files",
                    ],
                )?;
                parts.stories.push(Story {
                    id: f.one("id")?,
                    increment: f.optional("increment")?,
                    depends_on: f.list("depends")?,
                    placement: f.choice(
                        "placement",
                        &[
                            ("active", StoryPlacement::Active),
                            ("deferred", StoryPlacement::Deferred),
                            ("retired", StoryPlacement::Retired),
                        ],
                    )?,
                    acceptance: f.choice(
                        "acceptance",
                        &[
                            ("pending", Acceptance::Pending),
                            ("passed", Acceptance::Passed),
                        ],
                    )?,
                    failed_acceptance_passes: f.one("failed")?,
                    recheck_requirements: f.list("recheck")?,
                    waivers: f.list("waivers")?,
                    acceptance_test_files: f.list("test-files")?,
                });
                lines_of.stories.push(line);
            }
            "task" => {
                let f = Fields::parse(
                    lenient,
                    line,
                    &fields,
                    &[
                        "id",
                        "story",
                        "kind",
                        "increment",
                        "depends",
                        "done-when",
                        "covers",
                        "state",
                        "wait",
                        "changed-files",
                        "changed-summaries",
                        "findings",
                    ],
                )?;
                let paths: Vec<Text> = f.list("changed-files")?;
                let summaries: Vec<Text> = f.list("changed-summaries")?;
                if paths.len() != summaries.len() {
                    return Err(error(
                        line,
                        "changed-files and changed-summaries differ in length",
                    ));
                }
                parts.tasks.push(Task {
                    id: f.one("id")?,
                    story: f.one("story")?,
                    kind: f.one::<TaskKind>("kind")?,
                    increment: f.one("increment")?,
                    depends_on: f.list("depends")?,
                    definition_of_done: f.list::<CriterionId>("done-when")?,
                    covers: f.list("covers")?,
                    state: f.one::<TaskState>("state")?,
                    wait_reason: f.optional("wait")?,
                    changed_files: paths
                        .into_iter()
                        .zip(summaries)
                        .map(|(path, summary)| ChangedFile { path, summary })
                        .collect(),
                    open_findings: f.list("findings")?,
                });
                lines_of.tasks.push(line);
            }
            "question" => {
                let f = Fields::parse(
                    lenient,
                    line,
                    &fields,
                    &["id", "item", "text", "options", "default"],
                )?;
                parts.questions.push(Question {
                    id: f.one("id")?,
                    item_key: f.one("item")?,
                    text: f.one("text")?,
                    options: f.list("options")?,
                    default: f.one("default")?,
                });
                lines_of.questions.push(line);
            }
            "finding" => {
                let f = Fields::parse(
                    lenient,
                    line,
                    &fields,
                    &[
                        "id", "date", "agent", "item", "location", "status", "reason", "reopened",
                        "text",
                    ],
                )?;
                let closed = f.choice("status", &[("open", false), ("closed", true)])?;
                let reason: Option<Text> = f.optional("reason")?;
                if closed != reason.is_some() {
                    return Err(error(
                        line,
                        "a closed finding needs a reason, and an open finding has none",
                    ));
                }
                let reopened: Option<Text> = f.optional("reopened")?;
                if closed && reopened.is_some() {
                    return Err(error(line, "a closed finding has no reopen reason"));
                }
                parts.findings.push(Finding {
                    id: f.one("id")?,
                    date: f.date("date")?,
                    agent: f.one("agent")?,
                    item_key: f.one("item")?,
                    location: f.one("location")?,
                    text: f.one("text")?,
                    closed: reason,
                    reopened,
                });
                lines_of.findings.push(line);
            }
            "request" => {
                if lenient {
                    return Err(error(
                        line,
                        "an import starts with an empty request log, so it holds no request records",
                    ));
                }
                let f = Fields::parse(lenient, line, &fields, &["id", "command", "output"])?;
                let command = unescape_items(f.raw("command"), line, "command")?;
                let [output] =
                    <[String; 1]>::try_from(unescape_items(f.raw("output"), line, "output")?)
                        .map_err(|_| error(line, "field output holds more than one value"))?;
                for value in command.iter().chain([&output]) {
                    crate::id::check_logged(value)
                        .map_err(|problem| error(line, format!("request log: {problem}")))?;
                }
                if command.iter().any(String::is_empty) {
                    return Err(error(line, "field command holds an empty argument"));
                }
                parts.requests.push(RequestRecord {
                    id: f.one("id")?,
                    command,
                    output,
                });
                lines_of.requests.push(line);
            }
            _ => {
                let f = Fields::parse(
                    lenient,
                    line,
                    &fields,
                    &[
                        "date",
                        "agent",
                        "item",
                        "question-id",
                        "approves",
                        "question",
                        "text",
                    ],
                )?;
                parts.answers.push(Answer {
                    date: f.date("date")?,
                    agent: f.one("agent")?,
                    item_key: f.one("item")?,
                    question_id: f.optional("question-id")?,
                    approves_plan: f.choice("approves", &[("yes", true), ("no", false)])?,
                    question: f.one("question")?,
                    answer: f.answer_text("text")?,
                });
                lines_of.answers.push(line);
            }
        }
    }
    check(&parts, &lines_of)?;
    let plan = Plan::from_checked_parts(parts);
    if lenient {
        return Ok(plan);
    }
    // Only the form the tool writes is accepted,
    // so that a load and a save without a change keep the file byte-identical,
    // WFST-AR-00040.
    let canonical = write(&plan);
    if canonical != text {
        let line = canonical
            .lines()
            .zip(text.lines())
            .position(|(expected, actual)| expected != actual)
            .map_or_else(
                || canonical.lines().count().min(text.lines().count()) + 1,
                |index| index + 1,
            );
        return Err(error(
            line,
            "the record is not in the form the tool writes: fields in the fixed order, numbers without sign or leading zero",
        ));
    }
    Ok(plan)
}

/// The line number of each item, for consistency errors.
#[derive(Default)]
struct Lines {
    increments: Vec<usize>,
    requirements: Vec<usize>,
    stories: Vec<usize>,
    tasks: Vec<usize>,
    questions: Vec<usize>,
    answers: Vec<usize>,
    requests: Vec<usize>,
    findings: Vec<usize>,
}

fn duplicate_in<T: PartialEq>(items: &[T]) -> bool {
    items
        .iter()
        .enumerate()
        .any(|(index, item)| items[..index].contains(item))
}

/// Returns the first node, in file order, that lies on a dependency cycle.
/// `edges[node]` lists the nodes that `node` depends on.
fn first_in_cycle(edges: &[Vec<usize>]) -> Option<usize> {
    // A node is on a cycle exactly when it can reach itself.
    (0..edges.len()).find(|&start| {
        let mut seen = vec![false; edges.len()];
        let mut stack: Vec<usize> = edges[start].clone();
        while let Some(node) = stack.pop() {
            if node == start {
                return true;
            }
            if !seen[node] {
                seen[node] = true;
                stack.extend(&edges[node]);
            }
        }
        false
    })
}

/// Checks that the parts describe a plan the commands could have built.
fn check(parts: &PlanParts, lines: &Lines) -> Result<(), FormatError> {
    let mut increments = HashSet::new();
    for (increment, line) in parts.increment_order.iter().zip(&lines.increments) {
        if !increments.insert(increment.as_str()) {
            return Err(error(*line, format!("increment {increment} appears twice")));
        }
    }

    // IDs are unique within and across stories, tasks, and requirements, WFST-FR-00075.
    let mut ids: HashSet<&str> = HashSet::new();
    let all_ids = parts
        .requirements
        .iter()
        .map(|req| req.id.as_str())
        .zip(&lines.requirements)
        .chain(
            parts
                .stories
                .iter()
                .map(|story| story.id.as_str())
                .zip(&lines.stories),
        )
        .chain(
            parts
                .tasks
                .iter()
                .map(|task| task.id.as_str())
                .zip(&lines.tasks),
        );
    for (id, line) in all_ids {
        if id == PLAN_KEY {
            return Err(error(*line, "ID plan is reserved for the plan approval"));
        }
        if !ids.insert(id) {
            return Err(error(*line, format!("ID {id} is used twice")));
        }
    }

    let requirement = |id: &RequirementId| parts.requirements.iter().find(|req| &req.id == id);
    for (req, line) in parts.requirements.iter().zip(&lines.requirements) {
        match (req.status, &req.superseded_by) {
            (RequirementStatus::Superseded, None) => {
                return Err(error(*line, "a superseded requirement needs replaced-by"));
            }
            (RequirementStatus::Superseded, Some(replacement)) => {
                if replacement == &req.id || requirement(replacement).is_none() {
                    return Err(error(
                        *line,
                        format!("replaced-by {replacement} is not another requirement"),
                    ));
                }
            }
            (_, Some(_)) => {
                return Err(error(
                    *line,
                    "replaced-by is only allowed for a superseded requirement",
                ));
            }
            (_, None) => {}
        }
    }

    let story = |id: &StoryId| parts.stories.iter().find(|story| &story.id == id);
    for (item, line) in parts.stories.iter().zip(&lines.stories) {
        match (item.placement, &item.increment) {
            (StoryPlacement::Active, None) => {
                return Err(error(*line, "an active story needs an increment"));
            }
            (StoryPlacement::Deferred, Some(_)) => {
                return Err(error(*line, "a deferred story has no increment"));
            }
            _ => {}
        }
        if let Some(increment) = &item.increment
            && !increments.contains(increment.as_str())
        {
            return Err(error(
                *line,
                format!("increment {increment} has no increment record"),
            ));
        }
        if duplicate_in(&item.depends_on) || duplicate_in(&item.recheck_requirements) {
            return Err(error(*line, "a list holds the same ID twice"));
        }
        for dependency in &item.depends_on {
            let known = story(dependency).filter(|dep| dep.id != item.id);
            match known {
                None => {
                    return Err(error(
                        *line,
                        format!("dependency {dependency} is not another story"),
                    ));
                }
                Some(dep) if dep.placement == StoryPlacement::Retired => {
                    return Err(error(*line, format!("dependency {dependency} is retired")));
                }
                Some(_) => {}
            }
        }
        if let Some(unknown) = item
            .recheck_requirements
            .iter()
            .find(|id| requirement(id).is_none())
        {
            return Err(error(
                *line,
                format!("re-check {unknown} is not a requirement"),
            ));
        }
    }

    let task = |id: &TaskId| parts.tasks.iter().find(|task| &task.id == id);
    for (item, line) in parts.tasks.iter().zip(&lines.tasks) {
        if story(&item.story).is_none() {
            return Err(error(*line, format!("story {} does not exist", item.story)));
        }
        if !increments.contains(item.increment.as_str()) {
            return Err(error(
                *line,
                format!("increment {} has no increment record", item.increment),
            ));
        }
        if duplicate_in(&item.depends_on)
            || duplicate_in(&item.covers)
            || duplicate_in(&item.definition_of_done)
        {
            return Err(error(*line, "a list holds the same ID twice"));
        }
        for dependency in &item.depends_on {
            match task(dependency).filter(|dep| dep.id != item.id) {
                None => {
                    return Err(error(
                        *line,
                        format!("dependency {dependency} is not another task"),
                    ));
                }
                Some(dep) if dep.state == TaskState::Retired => {
                    return Err(error(*line, format!("dependency {dependency} is retired")));
                }
                Some(_) => {}
            }
        }
        if let Some(unknown) = item.covers.iter().find(|id| requirement(id).is_none()) {
            return Err(error(
                *line,
                format!("covered {unknown} is not a requirement"),
            ));
        }
        if (item.state == TaskState::Waiting) != item.wait_reason.is_some() {
            return Err(error(
                *line,
                "a wait reason is required exactly when the task is waiting",
            ));
        }
    }

    // Commands can only depend on items that already exist, so they never build a cycle;
    // a cycle in the file would leave its tasks or stories waiting forever,
    // WFST-AR-00048.
    let story_dependencies: Vec<Vec<usize>> = parts
        .stories
        .iter()
        .map(|item| {
            item.depends_on
                .iter()
                .filter_map(|dep| parts.stories.iter().position(|story| &story.id == dep))
                .collect()
        })
        .collect();
    if let Some(index) = first_in_cycle(&story_dependencies) {
        return Err(error(
            lines.stories[index],
            "the story is part of a dependency cycle",
        ));
    }
    let task_dependencies: Vec<Vec<usize>> = parts
        .tasks
        .iter()
        .map(|item| {
            item.depends_on
                .iter()
                .filter_map(|dep| parts.tasks.iter().position(|task| &task.id == dep))
                .collect()
        })
        .collect();
    if let Some(index) = first_in_cycle(&task_dependencies) {
        return Err(error(
            lines.tasks[index],
            "the task is part of a dependency cycle",
        ));
    }

    // Findings are numbered in the order they were recorded,
    // so the n-th one is Finding-n;
    // the item must be a task or a story, and no two findings share location and text.
    for (index, (finding, line)) in parts.findings.iter().zip(&lines.findings).enumerate() {
        if finding.id.as_str() != format!("Finding-{}", index + 1) {
            return Err(error(
                *line,
                format!("finding ID {} is out of sequence", finding.id),
            ));
        }
        let key = finding.item_key.as_str();
        let known = parts.tasks.iter().any(|task| task.id.as_str() == key)
            || parts.stories.iter().any(|story| story.id.as_str() == key);
        if !known {
            return Err(error(*line, format!("{key} is not a task or story")));
        }
        let earlier = &parts.findings[..index];
        if earlier
            .iter()
            .any(|other| other.location == finding.location && other.text == finding.text)
        {
            return Err(error(*line, "the same finding is recorded twice"));
        }
    }

    let mut request_ids: HashSet<&str> = HashSet::new();
    for (request, line) in parts.requests.iter().zip(&lines.requests) {
        if !request_ids.insert(request.id.as_str()) {
            return Err(error(
                *line,
                format!("request ID {} appears twice", request.id),
            ));
        }
    }

    let mut question_ids: HashSet<&str> = HashSet::new();
    for (question, line) in parts.questions.iter().zip(&lines.questions) {
        if !question_ids.insert(question.id.as_str()) {
            return Err(error(
                *line,
                format!("question ID {} is used twice", question.id),
            ));
        }
    }
    for (answer, line) in parts.answers.iter().zip(&lines.answers) {
        if let Some(id) = &answer.question_id
            && !question_ids.insert(id.as_str())
        {
            return Err(error(*line, format!("question ID {id} is used twice")));
        }
        if answer.approves_plan && answer.item_key.as_str() != PLAN_KEY {
            return Err(error(
                *line,
                "only an answer about plan can approve the plan",
            ));
        }
    }
    Ok(())
}
