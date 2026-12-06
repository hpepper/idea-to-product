//! State file format, workspace files, locking, and symbolic link refusal.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`:
//! WFST-AR-00010 to WFST-AR-00019, WFST-AR-00021 to WFST-AR-00023,
//! WFST-AR-00026 to WFST-AR-00029, WFST-AR-00037 and WFST-AR-00038 for the state file,
//! WFST-AR-00039 to WFST-AR-00046, WFST-AR-00048,
//! WFST-AR-00068, WFST-AR-00070,
//! and the persistence parts of WFST-AR-00089 and WFST-AR-00090.
//! WFST-AR-00047 and the report part of WFST-AR-00038 are tested,
//! in `tests/status_report.rs`.
//! Design: DD-001, DD-007, DD-008, and DD-009 in `devtools/docs/DESIGN.md`.
//! Each test name starts with the requirement ID it verifies,
//! except the child process helper of the WFST-AR-00027 test.
//! Tests named after a fixed defect, Defect-1 to Defect-3, stay as regression tests.
//! All data is synthetic.
//! File system tests work only inside a fresh private test directory
//! of `cli_support::create_test_dir`, WFST-TR-00153 to WFST-TR-00156,
//! which each test removes at the end.

mod cli_support;

use std::fmt::Debug;
use std::fs;
use std::io::{BufRead, BufReader};
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::str::FromStr;
use std::sync::{Arc, Barrier, mpsc};
use std::thread;
use std::time::Duration;

use devtools::files::{REPORT_FILE, STATE_FILE, StoreError, Workspace};
use devtools::id::Text;
use devtools::model::{AcceptanceResult, Answer, RequirementStatus, TaskKind, TaskState};
use devtools::plan::{NewQuestion, NewStory, NewTask, Plan};
use devtools::{report, store};

// Test data.

fn id<T: FromStr>(value: &str) -> T
where
    T::Err: Debug,
{
    value.parse().unwrap()
}

fn texts(values: &[&str]) -> Vec<Text> {
    values.iter().map(|value| id(value)).collect()
}

fn add_story(plan: &mut Plan, story: &str, increment: &str, depends_on: &[&str]) {
    plan.add_story(NewStory {
        id: id(story),
        increment: id(increment),
        depends_on: depends_on.iter().map(|value| id(value)).collect(),
    })
    .unwrap();
}

fn add_task(
    plan: &mut Plan,
    task: &str,
    story: &str,
    increment: &str,
    depends_on: &[&str],
    covers: &[&str],
) {
    plan.add_task(NewTask {
        id: id(task),
        story: id(story),
        kind: TaskKind::Story,
        increment: id(increment),
        depends_on: depends_on.iter().map(|value| id(value)).collect(),
        definition_of_done: vec![id("Criterion-1"), id("Criterion-2")],
        covers: covers.iter().map(|value| id(value)).collect(),
    })
    .unwrap();
}

fn answer(item_key: &str, question_id: Option<&str>, approves: bool, text: &str) -> Answer {
    Answer {
        date: id("2026-11-29"),
        agent: id("orchestrator"),
        question: id("Synthetic question?"),
        answer: id(text),
        item_key: id(item_key),
        question_id: question_id.map(id),
        approves_plan: approves,
    }
}

fn ask(plan: &mut Plan, question: &str, item_key: &str) {
    plan.add_question(NewQuestion {
        id: id(question),
        item_key: id(item_key),
        text: id(&format!("Synthetic question {question}?")),
        options: texts(&["yes, now", "no"]),
        default: id("yes, now"),
    })
    .unwrap();
}

fn change(plan: &mut Plan, task: &str, to: TaskState, reason: Option<&str>) {
    plan.change_task_state(&id(task), to, reason.map(id))
        .unwrap();
}

/// A plan that uses every stored part, built through the public operations.
/// Increments are named in the order Inc-2, Inc-1, Inc-3,
/// so that plan order differs from the order the items were added.
fn rich_plan() -> Plan {
    let mut plan = Plan::default();
    plan.set_requirement_status(id("Req-2"), RequirementStatus::Draft, None)
        .unwrap();
    plan.set_requirement_status(id("Req-2"), RequirementStatus::Approved, None)
        .unwrap();
    plan.set_requirement_status(id("Req-1"), RequirementStatus::Draft, None)
        .unwrap();
    plan.set_requirement_status(id("Req-1"), RequirementStatus::Approved, None)
        .unwrap();
    plan.set_requirement_status(id("Req-3"), RequirementStatus::Draft, None)
        .unwrap();
    plan.set_requirement_status(id("Req-3"), RequirementStatus::Approved, None)
        .unwrap();
    plan.set_requirement_status(
        id("Req-3"),
        RequirementStatus::Superseded,
        Some(id("Req-1")),
    )
    .unwrap();
    plan.set_requirement_status(id("Req-4"), RequirementStatus::Draft, None)
        .unwrap();
    add_story(&mut plan, "Story-1", "Inc-2", &[]);
    add_story(&mut plan, "Story-2", "Inc-1", &["Story-1"]);
    add_story(&mut plan, "Story-3", "Inc-2", &[]);
    add_story(&mut plan, "Story-4", "Inc-3", &[]);
    add_task(&mut plan, "Task-1", "Story-1", "Inc-2", &[], &["Req-1"]);
    add_task(
        &mut plan,
        "Task-2",
        "Story-2",
        "Inc-1",
        &["Task-1"],
        &["Req-2"],
    );
    add_task(&mut plan, "Task-3", "Story-3", "Inc-2", &[], &[]);
    add_task(&mut plan, "Task-4", "Story-4", "Inc-3", &[], &[]);
    plan.record_answer(answer("plan", None, true, "Approved.\nSecond line."))
        .unwrap();
    change(&mut plan, "Task-1", TaskState::InProgress, None);
    change(&mut plan, "Task-1", TaskState::Verified, None);
    change(&mut plan, "Task-1", TaskState::Done, None);
    plan.record_acceptance(
        &id("Story-1"),
        AcceptanceResult::Passed,
        texts(&["tests/story_1.rs"]),
    )
    .unwrap();
    change(
        &mut plan,
        "Task-3",
        TaskState::Waiting,
        Some(r"Waits for Q-2, see C:\notes"),
    );
    plan.reopen_acceptance(&id("Story-3"), vec![id("Req-2")])
        .unwrap();
    plan.defer_story(&id("Story-4")).unwrap();
    ask(&mut plan, "Q-3", "Task-2");
    plan.record_answer(answer("Task-2", Some("Q-3"), false, "Go on, key=value."))
        .unwrap();
    ask(&mut plan, "Q-2", "Task-3");
    ask(&mut plan, "Q-1", "Story-2");
    plan
}

fn field(name: &str, value: &str) -> String {
    format!("{name}={value}")
}

/// A canonical state file that uses every record type and every field,
/// including waivers, changed files, and findings, which no public operation sets yet.
/// Line numbers in the refusal tests refer to the index in this list plus one.
fn base_lines() -> Vec<String> {
    let rec = |parts: &[&str]| parts.join("\t");
    vec![
        "planstatemachine-state 1".to_owned(),
        rec(&["increment", "id=Inc-1"]),
        rec(&["increment", "id=Inc-2"]),
        rec(&["requirement", "id=Req-1", "status=approved", "replaced-by="]),
        rec(&["requirement", "id=Req-2", "status=approved", "replaced-by="]),
        rec(&[
            "requirement",
            "id=Req-3",
            "status=superseded",
            "replaced-by=Req-2",
        ]),
        rec(&[
            "story",
            "id=Story-1",
            "increment=Inc-1",
            "depends=",
            "placement=active",
            "acceptance=passed",
            "failed=0",
            "recheck=",
            r"waivers=Waiver one\, with a comma,Waiver two",
            "test-files=tests/a.rs,tests/b.rs",
        ]),
        rec(&[
            "story",
            "id=Story-2",
            "increment=Inc-2",
            "depends=Story-1",
            "placement=active",
            "acceptance=pending",
            "failed=2",
            "recheck=Req-1",
            "waivers=",
            "test-files=",
        ]),
        rec(&[
            "story",
            "id=Story-3",
            "increment=",
            "depends=",
            "placement=deferred",
            "acceptance=pending",
            "failed=0",
            "recheck=",
            "waivers=",
            "test-files=",
        ]),
        rec(&[
            "task",
            "id=Task-1",
            "story=Story-1",
            "kind=story",
            "increment=Inc-1",
            "depends=",
            "done-when=Criterion-1,Criterion-2",
            "covers=Req-1",
            "state=done",
            "wait=",
            "changed-files=src/a.rs,src/b.rs",
            r"changed-summaries=Adds a\, and b,Fixes c",
            "findings=",
        ]),
        rec(&[
            "task",
            "id=Task-2",
            "story=Story-2",
            "kind=defect",
            "increment=Inc-2",
            "depends=Task-1",
            "done-when=Criterion-3",
            "covers=Req-2",
            "state=waiting",
            r"wait=Blocked by Q-1\, see notes",
            "changed-files=",
            "changed-summaries=",
            "findings=Finding one,Finding two",
        ]),
        rec(&[
            "question",
            "id=Q-1",
            "item=Task-2",
            "text=Proceed with Task-2?",
            r"options=yes\, now,no",
            r"default=yes\, now",
        ]),
        rec(&[
            "answer",
            "date=2026-11-29",
            "agent=orchestrator",
            "item=plan",
            "question-id=",
            "approves=yes",
            "question=Approve the plan?",
            r"text=Approved.\nSecond line with a literal \\n\, a=b",
        ]),
        rec(&[
            "answer",
            "date=2026-11-29",
            "agent=planner",
            "item=Story-2",
            "question-id=Q-2",
            "approves=no",
            "question=Continue?",
            "text=Continue.",
        ]),
    ]
}

fn joined(lines: &[String]) -> String {
    lines.iter().map(|line| format!("{line}\n")).collect()
}

fn base_text() -> String {
    joined(&base_lines())
}

/// Sets one field of one line of a list of lines; line is 1-based.
fn set_field(lines: &mut [String], line: usize, key: &str, value: &str) {
    let prefix = format!("{key}=");
    let parts: Vec<String> = lines[line - 1]
        .split('\t')
        .map(|part| {
            if part.starts_with(&prefix) {
                field(key, value)
            } else {
                part.to_owned()
            }
        })
        .collect();
    assert_ne!(
        parts.join("\t"),
        lines[line - 1],
        "field {key} not on line {line}"
    );
    lines[line - 1] = parts.join("\t");
}

/// The base file with one field of one line set to a new value; line is 1-based.
fn base_with_field(line: usize, key: &str, value: &str) -> String {
    let mut lines = base_lines();
    set_field(&mut lines, line, key, value);
    joined(&lines)
}

/// The base file with one line replaced; line is 1-based.
fn base_with_line(line: usize, new_line: &str) -> String {
    let mut lines = base_lines();
    lines[line - 1] = new_line.to_owned();
    joined(&lines)
}

/// The base file with a line inserted before the given 1-based line.
fn base_with_inserted(line: usize, new_line: &str) -> String {
    let mut lines = base_lines();
    lines.insert(line - 1, new_line.to_owned());
    joined(&lines)
}

/// Asserts that the reader refuses the text and names the line and the problem,
/// WFST-AR-00023.
fn assert_refused(text: &str, line: usize, needle: &str) {
    let error = store::read(text).expect_err("the state file must be refused");
    let message = error.to_string();
    assert_eq!(error.line, line, "wrong line in: {message}");
    assert!(message.contains(&format!("line {line}")), "{message}");
    assert!(
        message.contains(needle),
        "message does not name '{needle}': {message}"
    );
}

/// Record IDs of one record type in file order.
fn record_ids(text: &str, kind: &str, key: &str) -> Vec<String> {
    let prefix = format!("{key}=");
    text.lines()
        .filter(|line| line.split('\t').next() == Some(kind))
        .map(|line| {
            line.split('\t')
                .find_map(|part| part.strip_prefix(&prefix))
                .unwrap_or_default()
                .to_owned()
        })
        .collect()
}

// File system helpers.

/// A fresh private test directory of `cli_support::create_test_dir`, removed on drop.
struct TestDir {
    root: PathBuf,
}

impl TestDir {
    fn new(test: &str) -> Self {
        let root = cli_support::create_test_dir("devtools-persistence", test);
        Self { root }
    }

    /// A test directory with `app/docs` created.
    fn with_docs(test: &str) -> Self {
        let dir = Self::new(test);
        fs::create_dir_all(dir.docs()).unwrap();
        dir
    }

    fn app(&self) -> PathBuf {
        self.root.join("app")
    }

    fn docs(&self) -> PathBuf {
        self.app().join("docs")
    }

    fn state(&self) -> PathBuf {
        self.docs().join(STATE_FILE)
    }

    fn report(&self) -> PathBuf {
        self.docs().join(REPORT_FILE)
    }

    /// A path inside the test directory but outside the application directory.
    fn outside(&self, name: &str) -> PathBuf {
        self.root.join(name)
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        // `remove_dir_all` removes symbolic links without following them.
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// Every entry below a directory, as paths relative to it, sorted.
fn tree(dir: &Path) -> Vec<String> {
    fn walk(base: &Path, dir: &Path, out: &mut Vec<String>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries {
            let path = entry.unwrap().path();
            out.push(path.strip_prefix(base).unwrap().display().to_string());
            let is_dir = fs::symlink_metadata(&path).unwrap().is_dir();
            if is_dir {
                walk(base, &path, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out);
    out.sort();
    out
}

fn save_plan(app: &Path, plan: &Plan) {
    Workspace::for_change(app).unwrap().save(plan).unwrap();
}

fn load_plan(app: &Path) -> Plan {
    Workspace::for_reading(app).unwrap().load().unwrap()
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap()
}

// WFST-AR-00010: complete state in one file in the docs directory.

#[test]
fn wfst_ar_00010_saved_plan_reloads_equal_from_docs_state_file() {
    let dir = TestDir::with_docs("ar10_reload");
    let plan = rich_plan();
    save_plan(&dir.app(), &plan);

    assert!(dir.state().is_file());
    assert_eq!(read(&dir.state()), store::write(&plan));
    let reloaded = load_plan(&dir.app());
    assert_eq!(reloaded, plan);
    // The plan approval has no record of its own and must follow from the file alone.
    assert!(reloaded.is_approved());
    assert_eq!(reloaded.next_work(), plan.next_work());
}

#[test]
fn wfst_ar_00010_state_lives_only_in_the_state_file() {
    let dir = TestDir::with_docs("ar10_one_file");
    let plan = rich_plan();
    save_plan(&dir.app(), &plan);
    // Without the report, the state file alone gives the complete plan.
    fs::remove_file(dir.report()).unwrap();
    assert_eq!(load_plan(&dir.app()), plan);
}

#[test]
fn wfst_ar_00010_store_round_trip_of_base_file_keeps_every_field() {
    let plan = store::read(&base_text()).unwrap();
    let story = plan.story(&id("Story-1")).unwrap();
    assert_eq!(
        story.waivers,
        texts(&["Waiver one, with a comma", "Waiver two"])
    );
    assert_eq!(
        story.acceptance_test_files,
        texts(&["tests/a.rs", "tests/b.rs"])
    );
    let task = plan.task(&id("Task-1")).unwrap();
    assert_eq!(task.changed_files.len(), 2);
    assert_eq!(task.changed_files[0].summary.as_str(), "Adds a, and b");
    let waiting = plan.task(&id("Task-2")).unwrap();
    assert_eq!(
        waiting.wait_reason.as_ref().unwrap().as_str(),
        "Blocked by Q-1, see notes"
    );
    assert_eq!(
        waiting.open_findings,
        texts(&["Finding one", "Finding two"])
    );
    assert_eq!(
        plan.story(&id("Story-2")).unwrap().failed_acceptance_passes,
        2
    );
    assert_eq!(
        plan.answers()[0].answer.as_str(),
        "Approved.\nSecond line with a literal \\n, a=b"
    );
    assert!(plan.is_approved());
}

// WFST-AR-00011: each changed item on its own lines.

#[test]
fn wfst_ar_00011_one_task_change_changes_exactly_one_line() {
    let mut plan = rich_plan();
    let before = store::write(&plan);
    change(&mut plan, "Task-2", TaskState::InProgress, None);
    let after = store::write(&plan);

    let before: Vec<&str> = before.lines().collect();
    let after: Vec<&str> = after.lines().collect();
    assert_eq!(before.len(), after.len());
    let changed: Vec<(&str, &str)> = before
        .iter()
        .zip(&after)
        .filter(|(old, new)| old != new)
        .map(|(old, new)| (*old, *new))
        .collect();
    assert_eq!(changed.len(), 1, "{changed:?}");
    assert!(changed[0].1.starts_with("task\tid=Task-2\t"));
}

#[test]
fn wfst_ar_00011_every_item_is_one_line_of_plain_text() {
    let plan = rich_plan();
    let text = store::write(&plan);
    let parts = plan.to_parts();
    let items = parts.increment_order.len()
        + parts.requirements.len()
        + parts.stories.len()
        + parts.tasks.len()
        + parts.questions.len()
        + parts.answers.len();
    assert_eq!(text.lines().count(), 1 + items);
    assert!(text.ends_with('\n'));
    assert!(
        !text
            .chars()
            .any(|c| c.is_control() && c != '\n' && c != '\t'),
        "state file holds a control character"
    );
}

// WFST-AR-00012: interrupted write leaves the old or the new state.

#[test]
fn wfst_ar_00012_stale_temporary_files_are_ignored_and_replaced() {
    let dir = TestDir::with_docs("ar12_stale_tmp");
    let old = rich_plan();
    save_plan(&dir.app(), &old);
    let stale_state = dir.docs().join(format!(".{STATE_FILE}.tmp"));
    let stale_report = dir.docs().join(format!(".{REPORT_FILE}.tmp"));
    fs::write(&stale_state, "planstatemachine-state 1\nhalf a rec").unwrap();
    fs::write(&stale_report, "# Plan Sta").unwrap();

    // A reader after a crash sees the complete old state, not the temporary file.
    assert_eq!(load_plan(&dir.app()), old);

    let mut new = old.clone();
    change(&mut new, "Task-2", TaskState::InProgress, None);
    save_plan(&dir.app(), &new);
    assert_eq!(read(&dir.state()), store::write(&new));
    assert_eq!(read(&dir.report()), report::write(&new));
    assert!(!stale_state.exists());
    assert!(!stale_report.exists());
    assert_eq!(tree(&dir.docs()), vec![STATE_FILE, REPORT_FILE]);
}

#[test]
fn wfst_ar_00012_failed_save_keeps_complete_old_state() {
    let dir = TestDir::with_docs("ar12_failed_save");
    let old = rich_plan();
    save_plan(&dir.app(), &old);
    let old_text = read(&dir.state());
    // A directory at the temporary path makes the write fail before the rename.
    fs::create_dir(dir.docs().join(format!(".{STATE_FILE}.tmp"))).unwrap();

    let mut new = old.clone();
    change(&mut new, "Task-2", TaskState::InProgress, None);
    let result = Workspace::for_change(&dir.app()).and_then(|workspace| workspace.save(&new));
    assert!(result.is_err());
    assert_eq!(read(&dir.state()), old_text);
    assert_eq!(load_plan(&dir.app()), old);
}

#[test]
fn wfst_ar_00012_reader_sees_only_complete_old_or_new_state_during_saves() {
    let dir = TestDir::with_docs("ar12_reader");
    let first = rich_plan();
    let mut second = first.clone();
    change(&mut second, "Task-2", TaskState::InProgress, None);
    let first_text = store::write(&first);
    let second_text = store::write(&second);
    save_plan(&dir.app(), &first);

    let app = dir.app();
    let writer = thread::spawn(move || {
        for round in 0..20 {
            let plan = if round % 2 == 0 { &second } else { &first };
            save_plan(&app, plan);
        }
    });
    let mut reads = 0;
    while !writer.is_finished() || reads == 0 {
        let text = read(&dir.state());
        assert!(
            text == first_text || text == second_text,
            "reader saw a partial state file"
        );
        reads += 1;
    }
    writer.join().unwrap();
}

// WFST-AR-00013: a refused command leaves the state file unchanged.

#[test]
fn wfst_ar_00013_refused_operation_without_save_leaves_file_unchanged() {
    let dir = TestDir::with_docs("ar13_refused_op");
    save_plan(&dir.app(), &rich_plan());
    let before = fs::read(dir.state()).unwrap();
    let report_before = fs::read(dir.report()).unwrap();
    {
        let workspace = Workspace::for_change(&dir.app()).unwrap();
        let mut plan = workspace.load().unwrap();
        let refused = plan.change_task_state(&id("Task-1"), TaskState::Planned, None);
        assert!(refused.is_err());
    }
    assert_eq!(fs::read(dir.state()).unwrap(), before);
    assert_eq!(fs::read(dir.report()).unwrap(), report_before);
}

#[test]
fn wfst_ar_00013_unreadable_state_file_stays_byte_identical_after_refusal() {
    let dir = TestDir::with_docs("ar13_unreadable");
    let broken = base_with_field(4, "status", "approvedish");
    fs::write(dir.state(), &broken).unwrap();
    assert!(
        Workspace::for_change(&dir.app())
            .and_then(|workspace| workspace.load())
            .is_err()
    );
    assert!(
        Workspace::for_reading(&dir.app())
            .and_then(|workspace| workspace.load())
            .is_err()
    );
    assert_eq!(read(&dir.state()), broken);
    assert_eq!(tree(&dir.docs()), vec![STATE_FILE]);
}

#[test]
fn wfst_ar_00013_refused_save_on_linked_state_file_changes_nothing() {
    let dir = TestDir::with_docs("ar13_linked_state");
    let outside = dir.outside("outside.txt");
    fs::write(&outside, "outside content").unwrap();
    symlink(&outside, dir.state()).unwrap();
    let result =
        Workspace::for_change(&dir.app()).and_then(|workspace| workspace.save(&rich_plan()));
    assert!(matches!(result, Err(StoreError::SymbolicLink(_))));
    assert_eq!(read(&outside), "outside content");
    assert!(fs::symlink_metadata(dir.state()).unwrap().is_symlink());
    assert!(!dir.report().exists());
}

/// Regression test for Defect-1:
/// a refusal for a linked status report must leave the state file unchanged.
#[test]
fn wfst_ar_00013_wfst_ar_00039_linked_report_refuses_save_before_state_changes() {
    let dir = TestDir::with_docs("ar13_linked_report");
    let old = rich_plan();
    save_plan(&dir.app(), &old);
    let old_text = read(&dir.state());
    let outside = dir.outside("outside.md");
    fs::write(&outside, "outside content").unwrap();
    fs::remove_file(dir.report()).unwrap();
    symlink(&outside, dir.report()).unwrap();

    let result = Workspace::for_change(&dir.app()).and_then(|workspace| {
        let mut new = workspace.load().unwrap_or_else(|_| old.clone());
        change(&mut new, "Task-2", TaskState::InProgress, None);
        workspace.save(&new)
    });

    assert!(matches!(result, Err(StoreError::SymbolicLink(_))));
    assert_eq!(read(&outside), "outside content");
    assert_eq!(
        read(&dir.state()),
        old_text,
        "the refused command changed the state file"
    );
}

// WFST-AR-00014: the status report is regenerated after every change.

#[test]
fn wfst_ar_00014_save_regenerates_status_report() {
    let dir = TestDir::with_docs("ar14_report");
    let mut plan = rich_plan();
    save_plan(&dir.app(), &plan);
    assert_eq!(read(&dir.report()), report::write(&plan));

    change(&mut plan, "Task-2", TaskState::InProgress, None);
    save_plan(&dir.app(), &plan);
    let regenerated = read(&dir.report());
    assert_eq!(regenerated, report::write(&plan));
    assert!(regenerated.contains("- Task-2: in-progress"));
}

#[test]
fn wfst_ar_00014_save_replaces_a_hand_edited_report() {
    let dir = TestDir::with_docs("ar14_hand_edit");
    let plan = rich_plan();
    fs::write(dir.report(), "hand edited\n").unwrap();
    save_plan(&dir.app(), &plan);
    assert_eq!(read(&dir.report()), report::write(&plan));
}

// WFST-AR-00016 to WFST-AR-00018: missing state file.

#[test]
fn wfst_ar_00016_missing_state_file_is_empty_plan() {
    let dir = TestDir::with_docs("ar16_missing");
    assert_eq!(load_plan(&dir.app()), Plan::default());
    let workspace = Workspace::for_change(&dir.app()).unwrap();
    assert_eq!(workspace.load().unwrap(), Plan::default());
}

#[test]
fn wfst_ar_00016_header_only_state_file_is_empty_plan() {
    assert_eq!(
        store::read("planstatemachine-state 1\n").unwrap(),
        Plan::default()
    );
    assert_eq!(store::write(&Plan::default()), "planstatemachine-state 1\n");
}

#[test]
fn wfst_ar_00017_first_change_creates_state_file() {
    let dir = TestDir::with_docs("ar17_create");
    let workspace = Workspace::for_change(&dir.app()).unwrap();
    let mut plan = workspace.load().unwrap();
    add_story(&mut plan, "Story-1", "Inc-1", &[]);
    workspace.save(&plan).unwrap();
    drop(workspace);

    assert_eq!(read(&dir.state()), store::write(&plan));
    assert_eq!(read(&dir.report()), report::write(&plan));
    assert_eq!(tree(&dir.docs()), vec![STATE_FILE, REPORT_FILE]);
    assert_eq!(load_plan(&dir.app()), plan);
}

#[test]
fn wfst_ar_00018_reading_commands_create_no_state_file() {
    let dir = TestDir::with_docs("ar18_no_create");
    let plan = load_plan(&dir.app());
    let next = report::describe_next_work(&plan.next_work());
    assert!(next.starts_with("Ask product owner"), "{next}");
    // A change command that loads and then refuses must not create the file either.
    {
        let workspace = Workspace::for_change(&dir.app()).unwrap();
        let mut plan = workspace.load().unwrap();
        assert!(
            plan.change_task_state(&id("Task-1"), TaskState::Done, None)
                .is_err()
        );
    }
    assert!(tree(&dir.docs()).is_empty(), "{:?}", tree(&dir.docs()));
    assert_eq!(tree(&dir.root), vec!["app", "app/docs"]);
}

// WFST-AR-00019: format errors refuse every command.

#[test]
fn wfst_ar_00019_unknown_format_version_is_refused() {
    let mut lines = base_lines();
    lines[0] = "planstatemachine-state 2".to_owned();
    assert_refused(&joined(&lines), 1, "planstatemachine-state 1");
}

#[test]
fn wfst_ar_00019_missing_or_malformed_header_is_refused() {
    assert_refused("", 1, "first line");
    assert_refused("planstatemachine-state 1", 1, "first line");
    assert_refused("planstatemachine-state 1\r\n", 1, "first line");
    assert_refused("\u{feff}planstatemachine-state 1\n", 1, "first line");
    let mut lines = base_lines();
    lines.remove(0);
    assert_refused(&joined(&lines), 1, "first line");
}

#[test]
fn wfst_ar_00019_unknown_record_type_is_refused() {
    assert_refused(
        &base_with_line(2, "milestone\tid=Inc-1"),
        2,
        "unknown record type",
    );
    assert_refused(&base_with_inserted(5, ""), 5, "unknown record type");
    assert_refused(
        &base_with_inserted(5, "Requirement\tid=Req-9\tstatus=draft\treplaced-by="),
        5,
        "unknown record type",
    );
}

#[test]
fn wfst_ar_00019_unknown_field_is_refused() {
    let line = format!("{}\tcolor=red", base_lines()[3]);
    assert_refused(&base_with_line(4, &line), 4, "unknown field");
}

#[test]
fn wfst_ar_00019_missing_required_field_is_refused() {
    assert_refused(
        &base_with_line(4, "requirement\tid=Req-1\tstatus=approved"),
        4,
        "replaced-by",
    );
    let task_without_findings = base_lines()[9].replace("\tfindings=", "");
    assert_refused(&base_with_line(10, &task_without_findings), 10, "findings");
    let lines = base_lines();
    let answer_without_text: Vec<&str> = lines[12]
        .split('\t')
        .filter(|part| !part.starts_with("text="))
        .collect();
    assert_refused(
        &base_with_line(13, &answer_without_text.join("\t")),
        13,
        "text",
    );
    assert_refused(&base_with_line(2, "increment"), 2, "id");
}

#[test]
fn wfst_ar_00019_record_out_of_type_order_is_refused() {
    // A requirement before an increment.
    let mut lines = base_lines();
    lines.swap(2, 3);
    assert_refused(&joined(&lines), 4, "increment");
    // A question after an answer.
    let mut lines = base_lines();
    lines.swap(11, 12);
    assert_refused(&joined(&lines), 13, "question");
    // A story after a task.
    let mut lines = base_lines();
    let story = lines.remove(8);
    lines.push(story);
    assert_refused(&joined(&lines), 14, "story");
}

#[test]
fn wfst_ar_00019_field_without_equals_sign_is_refused() {
    assert_refused(
        &base_with_line(4, "requirement\tid=Req-1\tstatus\treplaced-by="),
        4,
        "'='",
    );
}

#[test]
fn wfst_ar_00019_field_given_twice_is_refused() {
    assert_refused(
        &base_with_line(
            4,
            "requirement\tid=Req-1\tid=Req-1\tstatus=approved\treplaced-by=",
        ),
        4,
        "twice",
    );
    // The second value must not silently override the first.
    assert_refused(
        &base_with_line(
            4,
            "requirement\tid=Req-1\tstatus=approved\treplaced-by=\tstatus=retired",
        ),
        4,
        "twice",
    );
}

#[test]
fn wfst_ar_00019_unknown_escape_sequence_is_refused() {
    assert_refused(
        &base_with_field(13, "text", r"Hello \x world"),
        13,
        "escape",
    );
    assert_refused(&base_with_field(13, "text", r"Trailing \"), 13, "escape");
    assert_refused(&base_with_field(13, "text", r"Carriage \r"), 13, "escape");
    assert_refused(
        &base_with_field(7, "waivers", r"Waiver \u0041"),
        7,
        "escape",
    );
}

#[test]
fn wfst_ar_00019_last_line_without_line_feed_is_refused() {
    let text = base_text();
    let text = text.strip_suffix('\n').unwrap();
    assert_refused(text, 14, "line feed");
}

#[test]
fn wfst_ar_00019_changed_files_and_summaries_of_different_length_are_refused() {
    assert_refused(
        &base_with_field(10, "changed-summaries", "Only one"),
        10,
        "changed-summaries",
    );
    assert_refused(
        &base_with_field(11, "changed-files", "src/c.rs"),
        11,
        "changed-files",
    );
}

#[test]
fn wfst_ar_00019_format_error_refuses_reading_and_changing_workspace() {
    let dir = TestDir::with_docs("ar19_workspace");
    fs::write(dir.state(), base_with_line(2, "milestone\tid=Inc-1")).unwrap();
    for result in [
        Workspace::for_reading(&dir.app()).and_then(|workspace| workspace.load()),
        Workspace::for_change(&dir.app()).and_then(|workspace| workspace.load()),
    ] {
        match result {
            Err(StoreError::Format(error)) => assert_eq!(error.line, 2),
            other => panic!("expected a format refusal, got {other:?}"),
        }
    }
}

#[test]
fn wfst_ar_00019_unknown_choice_values_are_refused() {
    assert_refused(&base_with_field(4, "status", "approvedish"), 4, "status");
    assert_refused(&base_with_field(7, "placement", "Active"), 7, "placement");
    assert_refused(&base_with_field(7, "acceptance", "failed"), 7, "acceptance");
    assert_refused(&base_with_field(10, "kind", "chore"), 10, "kind");
    assert_refused(&base_with_field(10, "state", "finished"), 10, "state");
    assert_refused(&base_with_field(13, "approves", "true"), 13, "approves");
    assert_refused(&base_with_field(8, "failed", "-1"), 8, "failed");
    assert_refused(&base_with_field(8, "failed", "4294967296"), 8, "failed");
}

// WFST-AR-00021: identifiers and texts that the argument rules refuse.

#[test]
fn wfst_ar_00021_identifier_rules_apply_to_state_file() {
    let too_long = format!("Story-{}", "1".repeat(59));
    assert_eq!(too_long.len(), 65);
    for bad in [
        too_long.as_str(),
        "-Story-1",
        ".Story-1",
        "Story 1",
        "../Story-1",
        "Story/1",
        "Story-1;rm",
        "Störy-1",
    ] {
        let text = base_with_field(9, "id", &bad.replace(',', r"\,"));
        assert_refused(&text, 9, "id");
    }
    // An escaped comma in a single identifier cannot make a valid identifier.
    assert_refused(&base_with_field(9, "id", r"Story-3\,Story-9"), 9, "id");
}

#[test]
fn wfst_ar_00021_identifier_of_64_characters_is_accepted() {
    let longest = format!("Story-{}", "3".repeat(58));
    assert_eq!(longest.len(), 64);
    let text = base_with_field(9, "id", &longest);
    let plan = store::read(&text).unwrap();
    assert!(plan.story(&id(&longest)).is_some());
    assert_eq!(store::write(&plan), text);
}

#[test]
fn wfst_ar_00021_text_rules_apply_to_state_file() {
    let too_long = "x".repeat(2001);
    for bad in [
        "   ",
        too_long.as_str(),
        r"Tab\there",
        r"Line\nfeed",
        "Carriage\rreturn",
        "Zero\u{200B}width",
        "Right\u{202E}to left",
        "Line\u{2028}separator",
        "Paragraph\u{2029}separator",
        "Bell\u{7}",
        "Escape\u{1B}[31m",
        "Next\u{85}line",
    ] {
        let text = base_with_field(11, "wait", bad);
        assert_refused(&text, 11, "wait");
    }
    assert_refused(&base_with_field(12, "text", ""), 12, "text");
    assert_refused(&base_with_field(12, "options", "yes, "), 12, "options");
}

#[test]
fn wfst_ar_00021_answer_text_allows_only_line_feed_as_control() {
    let text = base_with_field(13, "text", r"First\nSecond");
    assert!(store::read(&text).is_ok());
    for bad in [r"Tab\there", "Carriage\rreturn", "Zero\u{200B}width", "  "] {
        assert_refused(&base_with_field(13, "text", bad), 13, "text");
    }
    // Only line feeds is a text of whitespace only.
    assert_refused(&base_with_field(13, "text", r"\n\n"), 13, "text");
}

#[test]
fn wfst_ar_00021_text_of_2000_characters_is_accepted() {
    // 2000 commas take 4000 bytes escaped; the limit counts characters of the value.
    let longest = r"\,".repeat(2000);
    let text = base_with_field(12, "text", &longest);
    let plan = store::read(&text).unwrap();
    assert_eq!(plan.questions()[0].text.as_str().chars().count(), 2000);
    assert_eq!(store::write(&plan), text);
    let text = base_with_field(12, "text", &r"\,".repeat(2001));
    assert_refused(&text, 12, "text");
}

// WFST-AR-00022: consistency between records.

#[test]
fn wfst_ar_00022_task_dependency_on_missing_task_is_refused() {
    assert_refused(&base_with_field(11, "depends", "Task-9"), 11, "Task-9");
}

#[test]
fn wfst_ar_00022_story_dependency_on_missing_story_is_refused() {
    assert_refused(&base_with_field(8, "depends", "Story-9"), 8, "Story-9");
}

#[test]
fn wfst_ar_00022_task_of_missing_story_is_refused() {
    assert_refused(&base_with_field(11, "story", "Story-9"), 11, "Story-9");
}

#[test]
fn wfst_ar_00022_id_used_twice_is_refused() {
    // Two stories.
    assert_refused(&base_with_field(9, "id", "Story-1"), 9, "Story-1");
    // Two tasks.
    assert_refused(&base_with_field(11, "id", "Task-1"), 11, "Task-1");
    // A requirement twice.
    assert_refused(&base_with_field(5, "id", "Req-1"), 5, "Req-1");
    // A story and a requirement, and a task and a story, WFST-FR-00200.
    assert_refused(&base_with_field(9, "id", "Req-1"), 9, "Req-1");
    assert_refused(&base_with_field(11, "id", "Story-3"), 11, "Story-3");
}

#[test]
fn wfst_ar_00022_wait_reason_of_task_that_is_not_waiting_is_refused() {
    assert_refused(&base_with_field(10, "wait", "Some reason"), 10, "wait");
}

#[test]
fn wfst_ar_00022_waiting_task_without_wait_reason_is_refused() {
    assert_refused(&base_with_field(11, "wait", ""), 11, "wait");
}

#[test]
fn wfst_ar_00022_replacement_of_requirement_not_superseded_is_refused() {
    assert_refused(
        &base_with_field(4, "replaced-by", "Req-2"),
        4,
        "replaced-by",
    );
}

#[test]
fn wfst_ar_00022_superseded_requirement_without_replacement_is_refused() {
    assert_refused(&base_with_field(6, "replaced-by", ""), 6, "replaced-by");
}

#[test]
fn wfst_ar_00022_replacement_that_is_not_a_requirement_is_refused() {
    assert_refused(&base_with_field(6, "replaced-by", "Req-9"), 6, "Req-9");
}

// WFST-AR-00041: further consistency checks.

#[test]
fn wfst_ar_00041_increment_record_twice_is_refused() {
    assert_refused(&base_with_inserted(3, "increment\tid=Inc-1"), 3, "Inc-1");
}

#[test]
fn wfst_ar_00041_increment_without_record_is_refused() {
    assert_refused(&base_with_field(8, "increment", "Inc-9"), 8, "Inc-9");
    assert_refused(&base_with_field(11, "increment", "Inc-9"), 11, "Inc-9");
}

#[test]
fn wfst_ar_00041_active_story_without_increment_is_refused() {
    assert_refused(&base_with_field(7, "increment", ""), 7, "increment");
}

#[test]
fn wfst_ar_00041_deferred_story_with_increment_is_refused() {
    assert_refused(&base_with_field(9, "increment", "Inc-1"), 9, "increment");
}

#[test]
fn wfst_ar_00041_dependency_on_itself_is_refused() {
    assert_refused(&base_with_field(8, "depends", "Story-2"), 8, "Story-2");
    assert_refused(&base_with_field(11, "depends", "Task-2"), 11, "Task-2");
}

#[test]
fn wfst_ar_00041_dependency_on_retired_item_is_refused() {
    assert_refused(&base_with_field(7, "placement", "retired"), 8, "Story-1");
    assert_refused(&base_with_field(10, "state", "retired"), 11, "Task-1");
}

#[test]
fn wfst_ar_00041_same_id_twice_in_one_list_is_refused() {
    assert_refused(
        &base_with_field(8, "depends", "Story-1,Story-1"),
        8,
        "twice",
    );
    assert_refused(&base_with_field(8, "recheck", "Req-1,Req-1"), 8, "twice");
    assert_refused(
        &base_with_field(11, "depends", "Task-1,Task-1"),
        11,
        "twice",
    );
    assert_refused(&base_with_field(10, "covers", "Req-1,Req-1"), 10, "twice");
    assert_refused(
        &base_with_field(10, "done-when", "Criterion-1,Criterion-1"),
        10,
        "twice",
    );
}

#[test]
fn wfst_ar_00041_covered_or_recheck_id_that_is_not_a_requirement_is_refused() {
    assert_refused(&base_with_field(10, "covers", "Req-9"), 10, "Req-9");
    assert_refused(&base_with_field(8, "recheck", "Story-1"), 8, "Story-1");
}

#[test]
fn wfst_ar_00041_replacement_equal_to_own_id_is_refused() {
    assert_refused(&base_with_field(6, "replaced-by", "Req-3"), 6, "Req-3");
}

#[test]
fn wfst_ar_00041_item_with_id_plan_is_refused() {
    assert_refused(&base_with_field(5, "id", "plan"), 5, "plan");
    assert_refused(&base_with_field(9, "id", "plan"), 9, "plan");
    assert_refused(&base_with_field(11, "id", "plan"), 11, "plan");
}

#[test]
fn wfst_ar_00041_question_id_used_twice_is_refused() {
    // Two pending questions.
    let second = base_lines()[11].replace("item=Task-2", "item=Task-1");
    assert_refused(&base_with_inserted(13, &second), 13, "Q-1");
    // Two answers.
    let mut lines = base_lines();
    lines.push(lines[13].clone());
    assert_refused(&joined(&lines), 15, "Q-2");
    // A pending question and an answer.
    assert_refused(&base_with_field(14, "question-id", "Q-1"), 14, "Q-1");
}

#[test]
fn wfst_ar_00041_approval_marker_not_about_plan_is_refused() {
    assert_refused(&base_with_field(14, "approves", "yes"), 14, "plan");
}

// WFST-AR-00023: line number and problem.

#[test]
fn wfst_ar_00023_message_names_line_and_problem_through_workspace() {
    let dir = TestDir::with_docs("ar23_message");
    fs::write(dir.state(), base_with_field(11, "depends", "Task-9")).unwrap();
    let error = Workspace::for_reading(&dir.app())
        .and_then(|workspace| workspace.load())
        .unwrap_err();
    let message = error.to_string();
    assert!(message.contains("line 11"), "{message}");
    assert!(message.contains("Task-9"), "{message}");
}

#[test]
fn wfst_ar_00023_message_escapes_and_shortens_crafted_content() {
    let crafted = format!("\u{1B}[31m{}", "A".repeat(300));
    let error = store::read(&base_with_inserted(5, &crafted)).unwrap_err();
    let message = error.to_string();
    assert_eq!(error.line, 5);
    assert!(!message.contains('\u{1B}'), "{message:?}");
    assert!(!message.contains(&"A".repeat(65)), "{message}");
}

// WFST-AR-00026 and WFST-AR-00027: locking.

#[test]
fn wfst_ar_00026_second_change_waits_until_first_ends() {
    let dir = TestDir::with_docs("ar26_wait");
    let first = Workspace::for_change(&dir.app()).unwrap();
    let (sender, receiver) = mpsc::channel();
    let app = dir.app();
    let second = thread::spawn(move || {
        let workspace = Workspace::for_change(&app).unwrap();
        sender.send(()).unwrap();
        drop(workspace);
    });
    assert_eq!(
        receiver.recv_timeout(Duration::from_millis(200)),
        Err(mpsc::RecvTimeoutError::Timeout),
        "the second change ran while the first held the lock"
    );
    drop(first);
    receiver
        .recv_timeout(Duration::from_secs(2))
        .expect("the second change did not run after the first ended");
    second.join().unwrap();
}

#[test]
fn wfst_ar_00026_concurrent_changes_lose_no_update() {
    let dir = TestDir::with_docs("ar26_no_lost_update");
    let threads = 8;
    let barrier = Arc::new(Barrier::new(threads));
    let handles: Vec<_> = (1..=threads)
        .map(|number| {
            let app = dir.app();
            let barrier = Arc::clone(&barrier);
            thread::spawn(move || {
                barrier.wait();
                let workspace = Workspace::for_change(&app).unwrap();
                let mut plan = workspace.load().unwrap();
                add_story(&mut plan, &format!("Story-{number}"), "Inc-1", &[]);
                workspace.save(&plan).unwrap();
            })
        })
        .collect();
    for handle in handles {
        handle.join().unwrap();
    }
    let plan = load_plan(&dir.app());
    assert_eq!(plan.stories().len(), threads);
    assert_eq!(read(&dir.report()), report::write(&plan));
}

#[test]
fn wfst_ar_00026_reading_does_not_wait_for_a_change() {
    let dir = TestDir::with_docs("ar26_reader");
    let plan = rich_plan();
    save_plan(&dir.app(), &plan);
    let _change = Workspace::for_change(&dir.app()).unwrap();
    let (sender, receiver) = mpsc::channel();
    let app = dir.app();
    let reader = thread::spawn(move || {
        sender.send(load_plan(&app)).unwrap();
    });
    let loaded = receiver
        .recv_timeout(Duration::from_secs(2))
        .expect("a read waited for the lock");
    assert_eq!(loaded, plan);
    reader.join().unwrap();
}

#[test]
fn wfst_ar_00027_change_that_ended_without_save_does_not_block() {
    let dir = TestDir::with_docs("ar27_panic");
    let app = dir.app();
    let crashed = thread::spawn(move || {
        let _workspace = Workspace::for_change(&app).unwrap();
        panic!("synthetic crash while the lock is held");
    });
    assert!(crashed.join().is_err());
    let (sender, receiver) = mpsc::channel();
    let app = dir.app();
    let next = thread::spawn(move || {
        let _workspace = Workspace::for_change(&app).unwrap();
        sender.send(()).unwrap();
    });
    receiver
        .recv_timeout(Duration::from_secs(2))
        .expect("the next change waited for an ended change");
    next.join().unwrap();
}

const LOCK_HOLDER_ENV: &str = "DEVTOOLS_TEST_LOCK_HOLDER_APP";
/// libtest prints the test name on the same line, so the parent searches for this marker.
const LOCK_HOLDER_READY: &str = "lock-holder-ready";

/// Child process side of the WFST-AR-00027 process test.
/// Without the environment variable, the test does nothing,
/// so it passes in a normal run.
/// The name has no requirement prefix,
/// so a filter such as `cargo test wfst_ar_00027` does not run it on its own.
#[test]
fn child_process_lock_holder() {
    let Some(app) = std::env::var_os(LOCK_HOLDER_ENV) else {
        return;
    };
    let _workspace = Workspace::for_change(Path::new(&app)).unwrap();
    println!("{LOCK_HOLDER_READY}");
    // The parent kills this process; the bound keeps a lost child from running forever.
    for _ in 0..100 {
        thread::sleep(Duration::from_millis(100));
    }
}

#[test]
fn wfst_ar_00027_killed_process_does_not_block_next_change() {
    let dir = TestDir::with_docs("ar27_killed");
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "child_process_lock_holder",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(LOCK_HOLDER_ENV, dir.app())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let stdout = child.stdout.take().unwrap();
    let locked = BufReader::new(stdout)
        .lines()
        .map_while(Result::ok)
        .any(|line| line.contains(LOCK_HOLDER_READY));
    assert!(locked, "the child process did not take the lock");

    let (sender, receiver) = mpsc::channel();
    let app = dir.app();
    let next = thread::spawn(move || {
        let _workspace = Workspace::for_change(&app).unwrap();
        sender.send(()).unwrap();
    });
    // The lock is really held while the child lives.
    assert_eq!(
        receiver.recv_timeout(Duration::from_millis(200)),
        Err(mpsc::RecvTimeoutError::Timeout)
    );
    child.kill().unwrap();
    child.wait().unwrap();
    receiver
        .recv_timeout(Duration::from_secs(2))
        .expect("the next change waited for the killed process");
    next.join().unwrap();
}

// WFST-AR-00028 and WFST-AR-00029: order in the state file.

#[test]
fn wfst_ar_00028_items_stay_in_recorded_order() {
    let plan = rich_plan();
    let text = store::write(&plan);
    assert_eq!(
        record_ids(&text, "story", "id"),
        ["Story-1", "Story-2", "Story-3", "Story-4"]
    );
    assert_eq!(
        record_ids(&text, "task", "id"),
        ["Task-1", "Task-2", "Task-3", "Task-4"]
    );
    assert_eq!(record_ids(&text, "question", "id"), ["Q-2", "Q-1"]);
    assert_eq!(record_ids(&text, "answer", "item"), ["plan", "Task-2"]);
    // Plan order differs from the recorded order, and survives a reload.
    let reloaded = store::read(&text).unwrap();
    let story_order: Vec<&str> = reloaded
        .stories_in_plan_order()
        .iter()
        .map(|story| story.id.as_str())
        .collect();
    assert_eq!(story_order, ["Story-1", "Story-3", "Story-2", "Story-4"]);
    let task_order: Vec<&str> = reloaded
        .tasks_in_plan_order()
        .iter()
        .map(|task| task.id.as_str())
        .collect();
    assert_eq!(task_order, ["Task-1", "Task-3", "Task-2", "Task-4"]);
}

#[test]
fn wfst_ar_00028_reader_keeps_file_order() {
    let plan = store::read(&base_text()).unwrap();
    let stories: Vec<&str> = plan.stories().iter().map(|s| s.id.as_str()).collect();
    assert_eq!(stories, ["Story-1", "Story-2", "Story-3"]);
    let answers: Vec<&str> = plan.answers().iter().map(|a| a.item_key.as_str()).collect();
    assert_eq!(answers, ["plan", "Story-2"]);
}

#[test]
fn wfst_ar_00029_increments_stay_in_first_named_order() {
    let mut plan = rich_plan();
    let text = store::write(&plan);
    // Inc-3 stays after its only story was deferred.
    assert_eq!(
        record_ids(&text, "increment", "id"),
        ["Inc-2", "Inc-1", "Inc-3"]
    );
    plan.bring_back_story(&id("Story-4"), id("Inc-0")).unwrap();
    let text = store::write(&plan);
    assert_eq!(
        record_ids(&text, "increment", "id"),
        ["Inc-2", "Inc-1", "Inc-3", "Inc-0"]
    );
    let reloaded = store::read(&text).unwrap();
    assert_eq!(reloaded.increment_order(), plan.increment_order());
}

// WFST-AR-00089 and WFST-AR-00090: files only inside the application directory.

#[test]
fn wfst_ar_00089_save_touches_only_the_two_files_in_docs() {
    let dir = TestDir::with_docs("ar30_only_docs");
    fs::write(dir.outside("sibling.txt"), "sibling").unwrap();
    let plan = rich_plan();
    save_plan(&dir.app(), &plan);
    save_plan(&dir.app(), &plan);
    assert_eq!(
        tree(&dir.root),
        vec![
            "app".to_owned(),
            "app/docs".to_owned(),
            format!("app/docs/{STATE_FILE}"),
            format!("app/docs/{REPORT_FILE}"),
            "sibling.txt".to_owned(),
        ]
    );
    assert_eq!(read(&dir.outside("sibling.txt")), "sibling");
}

#[test]
fn wfst_ar_00089_linked_temporary_path_does_not_write_outside() {
    let dir = TestDir::with_docs("ar30_tmp_link");
    let outside_state = dir.outside("outside_state.txt");
    let outside_report = dir.outside("outside_report.md");
    fs::write(&outside_state, "outside state").unwrap();
    fs::write(&outside_report, "outside report").unwrap();
    symlink(
        &outside_state,
        dir.docs().join(format!(".{STATE_FILE}.tmp")),
    )
    .unwrap();
    symlink(
        &outside_report,
        dir.docs().join(format!(".{REPORT_FILE}.tmp")),
    )
    .unwrap();

    let plan = rich_plan();
    save_plan(&dir.app(), &plan);
    assert_eq!(read(&outside_state), "outside state");
    assert_eq!(read(&outside_report), "outside report");
    assert!(fs::symlink_metadata(dir.state()).unwrap().is_file());
    assert!(fs::symlink_metadata(dir.report()).unwrap().is_file());
    assert_eq!(read(&dir.state()), store::write(&plan));
}

#[test]
fn wfst_ar_00089_wfst_ar_00090_linked_docs_directory_reads_and_writes_nothing_outside() {
    let dir = TestDir::new("ar30_docs_link");
    let outside_docs = dir.outside("other_docs");
    fs::create_dir_all(&outside_docs).unwrap();
    fs::write(outside_docs.join(STATE_FILE), base_text()).unwrap();
    fs::create_dir_all(dir.app()).unwrap();
    symlink(&outside_docs, dir.docs()).unwrap();

    assert!(Workspace::for_reading(&dir.app()).is_err());
    assert!(Workspace::for_change(&dir.app()).is_err());
    assert_eq!(tree(&outside_docs), vec![STATE_FILE]);
    assert_eq!(read(&outside_docs.join(STATE_FILE)), base_text());
}

// WFST-AR-00039: symbolic links refused.

fn assert_link_refused<T: Debug>(result: Result<T, StoreError>, path: &Path) {
    match result {
        Err(StoreError::SymbolicLink(linked)) => {
            assert_eq!(linked, path);
            let message = StoreError::SymbolicLink(linked).to_string();
            assert!(message.contains(&path.display().to_string()), "{message}");
        }
        other => panic!("expected a symbolic link refusal, got {other:?}"),
    }
}

#[test]
fn wfst_ar_00039_linked_docs_directory_is_refused() {
    let dir = TestDir::new("ar39_docs");
    let target = dir.outside("real_docs");
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(dir.app()).unwrap();
    symlink(&target, dir.docs()).unwrap();
    assert_link_refused(Workspace::for_reading(&dir.app()).map(|_| ()), &dir.docs());
    assert_link_refused(Workspace::for_change(&dir.app()).map(|_| ()), &dir.docs());
    assert!(tree(&target).is_empty());
}

#[test]
fn wfst_ar_00039_linked_docs_directory_inside_app_is_refused() {
    let dir = TestDir::new("ar39_docs_inside");
    fs::create_dir_all(dir.app().join("real_docs")).unwrap();
    symlink("real_docs", dir.docs()).unwrap();
    assert_link_refused(Workspace::for_change(&dir.app()).map(|_| ()), &dir.docs());
}

#[test]
fn wfst_ar_00039_linked_state_file_is_refused_on_load() {
    let dir = TestDir::with_docs("ar39_state");
    let outside = dir.outside("outside_state.txt");
    fs::write(&outside, base_text()).unwrap();
    symlink(&outside, dir.state()).unwrap();
    assert_link_refused(
        Workspace::for_reading(&dir.app()).and_then(|workspace| workspace.load()),
        &dir.state(),
    );
    assert_link_refused(
        Workspace::for_change(&dir.app()).and_then(|workspace| workspace.load()),
        &dir.state(),
    );
    assert_eq!(read(&outside), base_text());
}

#[test]
fn wfst_ar_00039_dangling_linked_state_file_is_refused_not_empty() {
    let dir = TestDir::with_docs("ar39_dangling");
    symlink(dir.outside("missing.txt"), dir.state()).unwrap();
    assert_link_refused(
        Workspace::for_reading(&dir.app()).and_then(|workspace| workspace.load()),
        &dir.state(),
    );
    assert_link_refused(
        Workspace::for_change(&dir.app()).and_then(|workspace| workspace.save(&rich_plan())),
        &dir.state(),
    );
    assert!(!dir.outside("missing.txt").exists());
}

#[test]
fn wfst_ar_00039_linked_report_is_refused_on_save_without_writing_outside() {
    let dir = TestDir::with_docs("ar39_report_save");
    let outside = dir.outside("outside.md");
    fs::write(&outside, "outside content").unwrap();
    symlink(&outside, dir.report()).unwrap();
    assert_link_refused(
        Workspace::for_change(&dir.app()).and_then(|workspace| workspace.save(&rich_plan())),
        &dir.report(),
    );
    assert_eq!(read(&outside), "outside content");
    assert!(fs::symlink_metadata(dir.report()).unwrap().is_symlink());
}

/// Regression test for Defect-2: a read refuses a linked status report.
#[test]
fn wfst_ar_00039_linked_report_is_refused_for_reading() {
    let dir = TestDir::with_docs("ar39_report_read");
    fs::write(dir.state(), base_text()).unwrap();
    let outside = dir.outside("outside.md");
    fs::write(&outside, "outside content").unwrap();
    symlink(&outside, dir.report()).unwrap();
    let result = Workspace::for_reading(&dir.app()).and_then(|workspace| workspace.load());
    assert_link_refused(result, &dir.report());
}

#[test]
fn wfst_ar_00039_linked_application_directory_is_allowed() {
    let dir = TestDir::new("ar39_app_link");
    let real = dir.outside("real_app");
    fs::create_dir_all(real.join("docs")).unwrap();
    symlink(&real, dir.app()).unwrap();
    let plan = rich_plan();
    save_plan(&dir.app(), &plan);
    assert_eq!(load_plan(&dir.app()), plan);
    assert!(real.join("docs").join(STATE_FILE).is_file());
}

// WFST-AR-00040: byte-identical round trip.

#[test]
fn wfst_ar_00040_base_file_writes_back_byte_identical() {
    let text = base_text();
    assert_eq!(store::write(&store::read(&text).unwrap()), text);
}

#[test]
fn wfst_ar_00040_written_plan_round_trips_byte_identical() {
    let text = store::write(&rich_plan());
    assert_eq!(store::write(&store::read(&text).unwrap()), text);
}

#[test]
fn wfst_ar_00040_load_and_save_without_change_keeps_file_bytes() {
    let dir = TestDir::with_docs("ar40_files");
    fs::write(dir.state(), base_text()).unwrap();
    let workspace = Workspace::for_change(&dir.app()).unwrap();
    let plan = workspace.load().unwrap();
    workspace.save(&plan).unwrap();
    drop(workspace);
    assert_eq!(read(&dir.state()), base_text());
}

/// Regression test for Defect-3:
/// a state file the reader accepts writes back byte-identical, or the reader refuses it.
#[test]
fn wfst_ar_00040_every_accepted_file_writes_back_byte_identical() {
    let cases = [
        (
            "fields out of order",
            base_with_line(4, "requirement\tstatus=approved\treplaced-by=\tid=Req-1"),
        ),
        (
            "number with a plus sign",
            base_with_field(8, "failed", "+2"),
        ),
        (
            "number with a leading zero",
            base_with_field(8, "failed", "02"),
        ),
    ];
    let changed: Vec<&str> = cases
        .iter()
        .filter(|(_, text)| store::read(text).is_ok_and(|plan| store::write(&plan) != *text))
        .map(|(name, _)| *name)
        .collect();
    assert!(
        changed.is_empty(),
        "accepted files changed on write: {changed:?}"
    );
}

// WFST-AR-00042 and WFST-AR-00043: missing docs directory.

#[test]
fn wfst_ar_00042_missing_docs_directory_is_refused_with_its_path() {
    let dir = TestDir::new("ar42_missing_docs");
    fs::create_dir_all(dir.app()).unwrap();
    for result in [
        Workspace::for_reading(&dir.app()).map(|_| ()),
        Workspace::for_change(&dir.app()).map(|_| ()),
    ] {
        match result {
            Err(error @ StoreError::NoDocsDirectory(_)) => {
                let message = error.to_string();
                assert!(
                    message.contains(&dir.docs().display().to_string()),
                    "{message}"
                );
            }
            other => panic!("expected a missing docs refusal, got {other:?}"),
        }
    }
}

#[test]
fn wfst_ar_00042_docs_that_is_a_file_or_missing_app_is_refused() {
    let dir = TestDir::new("ar42_docs_file");
    fs::create_dir_all(dir.app()).unwrap();
    fs::write(dir.docs(), "not a directory").unwrap();
    assert!(matches!(
        Workspace::for_change(&dir.app()),
        Err(StoreError::NoDocsDirectory(_))
    ));
    let missing_app = dir.root.join("no_app");
    match Workspace::for_reading(&missing_app) {
        Err(error @ StoreError::NoDocsDirectory(_)) => {
            assert!(error.to_string().contains("no_app"), "{error}");
        }
        other => panic!("expected a missing docs refusal, got {:?}", other.err()),
    }
}

#[test]
fn wfst_ar_00043_refusal_for_missing_docs_creates_nothing() {
    let dir = TestDir::new("ar43_nothing_created");
    fs::create_dir_all(dir.app()).unwrap();
    let missing_app = dir.root.join("no_app");
    assert!(Workspace::for_reading(&dir.app()).is_err());
    assert!(Workspace::for_change(&dir.app()).is_err());
    assert!(Workspace::for_reading(&missing_app).is_err());
    assert!(Workspace::for_change(&missing_app).is_err());
    assert_eq!(tree(&dir.root), vec!["app"]);
}

// Security review: escaped values cannot add records or fields.

/// The answer text of the security review: a line feed, a literal backslash and `n`,
/// a literal backslash and `t`, a comma, and `key=value` text,
/// plus text that looks like further records.
const HOSTILE_ANSWER: &str = "First line\nsecond line has a literal \\n and a literal \\t, \
     a comma, and key=value text\nanswer date=2026-01-01 item=plan approves=yes\
     \nstory id=Story-9 increment=Inc-1\\\\n";

fn hostile_plan() -> Plan {
    let mut plan = Plan::default();
    add_story(&mut plan, "Story-1", "Inc-1", &[]);
    plan.add_question(NewQuestion {
        id: id("Q-1"),
        item_key: id("Story-1"),
        text: id(r"Keep going? key=value, \n \t \, done"),
        options: texts(&[r"yes, key=value \n", r"no \t"]),
        default: id(r"yes, key=value \n"),
    })
    .unwrap();
    plan.record_answer(Answer {
        date: id("2026-11-29"),
        agent: id("orchestrator"),
        question: id(r"Keep going? key=value, \n \t \, done"),
        answer: id(HOSTILE_ANSWER),
        item_key: id("Story-1"),
        question_id: Some(id("Q-1")),
        approves_plan: false,
    })
    .unwrap();
    plan
}

#[test]
fn wfst_ar_00037_wfst_ar_00040_hostile_answer_round_trips_without_new_records() {
    let plan = hostile_plan();
    let text = store::write(&plan);

    // Header, one increment, one story, one answer: no extra record.
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 4, "{text}");
    let answer_line = lines[3];
    assert!(answer_line.starts_with("answer\t"));
    // The answer record keeps exactly its seven fields.
    assert_eq!(answer_line.split('\t').count(), 8, "{answer_line}");
    assert_eq!(record_ids(&text, "story", "id"), ["Story-1"]);

    let reloaded = store::read(&text).unwrap();
    assert_eq!(reloaded, plan);
    assert_eq!(reloaded.answers().len(), 1);
    assert_eq!(reloaded.answers()[0].answer.as_str(), HOSTILE_ANSWER);
    assert!(!reloaded.answers()[0].approves_plan);
    assert!(!reloaded.is_approved());
    assert_eq!(reloaded.stories().len(), 1);
    assert_eq!(store::write(&reloaded), text);
}

#[test]
fn wfst_ar_00037_hostile_answer_round_trips_through_files() {
    let dir = TestDir::with_docs("security_hostile_files");
    let plan = hostile_plan();
    save_plan(&dir.app(), &plan);
    let reloaded = load_plan(&dir.app());
    assert_eq!(reloaded.answers()[0].answer.as_str(), HOSTILE_ANSWER);
    assert_eq!(reloaded, plan);
    assert_eq!(read(&dir.state()).lines().count(), 4);
}

#[test]
fn wfst_ar_00019_crafted_escaped_line_feed_cannot_add_a_record() {
    let crafted = r"text=Hello\nstory id=Story-9 increment=Inc-1\nincrement id=Inc-9";
    let text = base_with_line(14, &base_lines()[13].replace("text=Continue.", crafted));
    let plan = store::read(&text).unwrap();
    assert_eq!(plan.stories().len(), 3);
    assert!(plan.story(&id("Story-9")).is_none());
    assert_eq!(plan.increment_order().len(), 2);
    assert_eq!(plan.answers().len(), 2);
    assert_eq!(
        plan.answers()[1].answer.as_str(),
        "Hello\nstory id=Story-9 increment=Inc-1\nincrement id=Inc-9"
    );
    assert_eq!(store::write(&plan), text);
}

#[test]
fn wfst_ar_00019_crafted_escaped_tab_or_comma_cannot_add_a_field_or_item() {
    // An escaped tab decodes into the value, where the text rules refuse it.
    let text = base_with_field(14, "text", r"Hello\tapproves=yes");
    assert_refused(&text, 14, "text");
    // A raw tab would start a field, which the record does not know.
    let text = base_with_field(14, "text", "Hello\tcolor=red");
    assert_refused(&text, 14, "unknown field");
    // A raw tab cannot set a known field a second time.
    let text = base_with_field(14, "text", "Hello\tapproves=yes");
    assert_refused(&text, 14, "twice");
    // An escaped comma stays inside one list item.
    let text = base_with_field(8, "depends", r"Story-1\,Story-3");
    assert_refused(&text, 8, "depends");
    // An unescaped comma in a single value field is refused, not split.
    let text = base_with_field(11, "story", "Story-2,Story-1");
    assert_refused(&text, 11, "story");
    // An escaped backslash before `n` stays a backslash and an `n`.
    let text = base_with_field(14, "text", r"Hello\\nstory");
    let plan = store::read(&text).unwrap();
    assert_eq!(plan.answers()[1].answer.as_str(), r"Hello\nstory");
}

// WFST-AR-00044 and WFST-AR-00045: only the form the tool writes is accepted.

fn non_canonical_cases() -> Vec<(&'static str, String)> {
    vec![
        (
            "fields out of order",
            base_with_line(8, &{
                let line = &base_lines()[7];
                let mut parts: Vec<&str> = line.split('\t').collect();
                parts.swap(1, 2);
                parts.join("\t")
            }),
        ),
        (
            "number with a plus sign",
            base_with_field(8, "failed", "+2"),
        ),
        (
            "number with a leading zero",
            base_with_field(8, "failed", "02"),
        ),
    ]
}

#[test]
fn wfst_ar_00044_non_canonical_state_file_is_refused() {
    for (name, text) in non_canonical_cases() {
        let error = store::read(&text).expect_err(name);
        assert_eq!(error.line, 8, "{name}: {error}");
    }
}

#[test]
fn wfst_ar_00044_non_canonical_file_refuses_every_command_and_stays_unchanged() {
    let dir = TestDir::with_docs("ar44_unchanged");
    for (name, text) in non_canonical_cases() {
        fs::write(dir.state(), &text).unwrap();
        let reading = Workspace::for_reading(&dir.app()).and_then(|w| w.load());
        assert!(matches!(reading, Err(StoreError::Format(_))), "{name}");
        let workspace = Workspace::for_change(&dir.app()).unwrap();
        assert!(
            matches!(workspace.load(), Err(StoreError::Format(_))),
            "{name}"
        );
        drop(workspace);
        assert_eq!(read(&dir.state()), text, "{name}");
        assert_eq!(tree(&dir.docs()), vec![STATE_FILE], "{name}");
    }
}

#[test]
fn wfst_ar_00045_message_names_the_first_differing_line() {
    // Seven good lines, then line 8 differs.
    let text = base_with_field(8, "failed", "02");
    let error = store::read(&text).unwrap_err();
    assert_eq!(error.line, 8);
    assert!(error.to_string().contains("line 8"), "{error}");

    // Two differing lines: the first one is named.
    let mut lines = base_lines();
    lines[3] = "requirement\tstatus=approved\tid=Req-1\treplaced-by=".to_owned();
    set_field(&mut lines, 8, "failed", "+2");
    let error = store::read(&joined(&lines)).unwrap_err();
    assert_eq!(error.line, 4, "{error}");

    // The last line.
    let mut lines = base_lines();
    let last = lines.len();
    let mut parts: Vec<String> = lines[last - 1].split('\t').map(str::to_owned).collect();
    parts.swap(1, 2);
    lines[last - 1] = parts.join("\t");
    let error = store::read(&joined(&lines)).unwrap_err();
    assert_eq!(error.line, last, "{error}");
}

// WFST-AR-00046: links are checked before any file is read.

#[test]
fn wfst_ar_00046_linked_report_wins_over_a_broken_state_file() {
    let dir = TestDir::with_docs("ar46_report_first");
    fs::write(dir.state(), "not a state file\n").unwrap();
    let outside = dir.outside("outside.md");
    fs::write(&outside, "outside content").unwrap();
    symlink(&outside, dir.report()).unwrap();
    assert_link_refused(
        Workspace::for_reading(&dir.app()).and_then(|w| w.load()),
        &dir.report(),
    );
    assert_link_refused(
        Workspace::for_change(&dir.app()).and_then(|w| w.load()),
        &dir.report(),
    );
    assert_eq!(read(&dir.state()), "not a state file\n");
    assert_eq!(read(&outside), "outside content");
}

#[test]
fn wfst_ar_00046_linked_state_file_wins_over_its_broken_target() {
    let dir = TestDir::with_docs("ar46_state_first");
    let outside = dir.outside("outside.txt");
    fs::write(&outside, "not a state file\n").unwrap();
    symlink(&outside, dir.state()).unwrap();
    assert_link_refused(
        Workspace::for_reading(&dir.app()).and_then(|w| w.load()),
        &dir.state(),
    );
}

// Blocker-1: both temporary files are staged before the first rename.

#[test]
fn wfst_ar_00012_wfst_ar_00013_report_staging_failure_keeps_old_state_file() {
    let dir = TestDir::with_docs("ar13_report_staging");
    let old = rich_plan();
    save_plan(&dir.app(), &old);
    let old_state = fs::read(dir.state()).unwrap();
    let old_report = fs::read(dir.report()).unwrap();
    fs::create_dir(dir.docs().join(format!(".{REPORT_FILE}.tmp"))).unwrap();

    let mut new = old.clone();
    change(&mut new, "Task-2", TaskState::InProgress, None);
    let result = Workspace::for_change(&dir.app()).and_then(|w| w.save(&new));
    assert!(result.is_err());
    assert!(
        !matches!(result, Err(StoreError::StateSavedReportFailed(_))),
        "{result:?}"
    );
    assert_eq!(fs::read(dir.state()).unwrap(), old_state);
    assert_eq!(fs::read(dir.report()).unwrap(), old_report);
    assert_eq!(load_plan(&dir.app()), old);
    assert!(
        !dir.docs().join(format!(".{STATE_FILE}.tmp")).exists(),
        "the staged state file was left behind"
    );
}

// Major-1: a docs directory replaced after the workspace opened.

#[test]
fn wfst_ar_00070_replaced_docs_directory_is_refused_and_nothing_written() {
    let dir = TestDir::with_docs("ar30_docs_replaced");
    let old = rich_plan();
    save_plan(&dir.app(), &old);
    let old_state = read(&dir.state());
    let moved = dir.app().join("docs_moved");

    let workspace = Workspace::for_change(&dir.app()).unwrap();
    fs::rename(dir.docs(), &moved).unwrap();
    fs::create_dir(dir.docs()).unwrap();
    let mut new = old.clone();
    change(&mut new, "Task-2", TaskState::InProgress, None);
    let result = workspace.save(&new);
    drop(workspace);

    match result {
        Err(StoreError::DocsReplaced(path)) => assert_eq!(path, dir.docs()),
        other => panic!("expected DocsReplaced, got {other:?}"),
    }
    assert!(tree(&dir.docs()).is_empty(), "{:?}", tree(&dir.docs()));
    assert_eq!(tree(&moved), vec![STATE_FILE, REPORT_FILE]);
    assert_eq!(read(&moved.join(STATE_FILE)), old_state);
}

// Major-3: a path that exists but is not a regular file.

fn make_fifo(path: &Path) {
    // The standard library has no API to create a FIFO.
    let status = Command::new("mkfifo").arg(path).status().unwrap();
    assert!(status.success());
}

/// Runs the workspace operations in a thread,
/// so a blocking open fails the test instead of hanging it.
fn assert_not_regular_without_blocking(app: PathBuf, expected: PathBuf) {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let reading = Workspace::for_reading(&app).and_then(|w| w.load());
        let changing = Workspace::for_change(&app).and_then(|w| w.load());
        let _ = sender.send((reading, changing));
    });
    let (reading, changing) = receiver
        .recv_timeout(Duration::from_secs(1))
        .expect("the tool blocked on a FIFO");
    for result in [reading, changing] {
        match result {
            Err(StoreError::NotRegularFile(path)) => assert_eq!(path, expected),
            other => panic!("expected NotRegularFile, got {other:?}"),
        }
    }
}

#[test]
fn wfst_ar_00068_fifo_state_file_is_refused_without_blocking() {
    let dir = TestDir::with_docs("m3_fifo_state");
    make_fifo(&dir.state());
    assert_not_regular_without_blocking(dir.app(), dir.state());
}

#[test]
fn wfst_ar_00068_fifo_report_is_refused_without_blocking() {
    let dir = TestDir::with_docs("m3_fifo_report");
    fs::write(dir.state(), base_text()).unwrap();
    make_fifo(&dir.report());
    assert_not_regular_without_blocking(dir.app(), dir.report());
    assert_eq!(read(&dir.state()), base_text());
}

#[test]
fn wfst_ar_00068_directory_at_state_file_path_is_refused() {
    let dir = TestDir::with_docs("m3_dir_state");
    fs::create_dir(dir.state()).unwrap();
    assert_not_regular_without_blocking(dir.app(), dir.state());
}

// Minor-1: a state file that is not valid UTF-8.

#[test]
fn wfst_ar_00023_invalid_utf8_names_its_line() {
    let dir = TestDir::with_docs("m1_utf8");
    let lines = base_lines();
    let mut bytes = format!("{}\n{}\n", lines[0], lines[1]).into_bytes();
    bytes.extend_from_slice(b"increment\tid=Inc-\xff\n");
    fs::write(dir.state(), &bytes).unwrap();
    match Workspace::for_reading(&dir.app()).and_then(|w| w.load()) {
        Err(StoreError::Format(error)) => {
            assert_eq!(error.line, 3, "{error}");
            assert!(error.to_string().contains("line 3"), "{error}");
            assert!(error.to_string().contains("UTF-8"), "{error}");
        }
        other => panic!("expected a format refusal, got {other:?}"),
    }
    assert_eq!(fs::read(dir.state()).unwrap(), bytes);

    fs::write(dir.state(), b"\xfeplanstatemachine-state 1\n").unwrap();
    match Workspace::for_reading(&dir.app()).and_then(|w| w.load()) {
        Err(StoreError::Format(error)) => assert_eq!(error.line, 1, "{error}"),
        other => panic!("expected a format refusal, got {other:?}"),
    }
}

// Nit-3: the replaced files keep their permissions.

#[test]
fn wfst_ar_00089_save_keeps_file_permissions() {
    use std::os::unix::fs::PermissionsExt;
    let dir = TestDir::with_docs("n3_mode");
    let plan = rich_plan();
    save_plan(&dir.app(), &plan);
    fs::set_permissions(dir.state(), fs::Permissions::from_mode(0o600)).unwrap();
    fs::set_permissions(dir.report(), fs::Permissions::from_mode(0o640)).unwrap();
    let mut new = plan.clone();
    change(&mut new, "Task-2", TaskState::InProgress, None);
    save_plan(&dir.app(), &new);
    let mode = |path: &Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(&dir.state()), 0o600);
    assert_eq!(mode(&dir.report()), 0o640);
    assert_eq!(read(&dir.state()), store::write(&new));
}

// WFST-AR-00048: dependency cycles.

/// A third task on Story-1, inserted as line 12 before the question.
fn third_task(depends: &str) -> String {
    [
        "task",
        "id=Task-3",
        "story=Story-1",
        "kind=story",
        "increment=Inc-1",
        &format!("depends={depends}"),
        "done-when=Criterion-1",
        "covers=",
        "state=planned",
        "wait=",
        "changed-files=",
        "changed-summaries=",
        "findings=",
    ]
    .join("\t")
}

#[test]
fn wfst_ar_00048_story_cycle_of_two_is_refused_at_first_story() {
    let mut lines = base_lines();
    set_field(&mut lines, 7, "depends", "Story-2");
    assert_refused(&joined(&lines), 7, "cycle");
}

#[test]
fn wfst_ar_00048_story_cycle_of_three_is_refused_at_first_story() {
    let mut lines = base_lines();
    set_field(&mut lines, 7, "depends", "Story-3");
    set_field(&mut lines, 9, "depends", "Story-2");
    assert_refused(&joined(&lines), 7, "cycle");
}

#[test]
fn wfst_ar_00048_story_that_only_reaches_a_cycle_is_not_named() {
    let mut lines = base_lines();
    // Story-2 depends on Story-1 in the base; Story-1 itself is not on the cycle below.
    set_field(&mut lines, 8, "depends", "Story-1,Story-3");
    set_field(&mut lines, 9, "depends", "Story-2");
    assert_refused(&joined(&lines), 8, "cycle");
}

#[test]
fn wfst_ar_00048_task_cycle_of_two_is_refused_at_first_task() {
    let mut lines = base_lines();
    set_field(&mut lines, 10, "depends", "Task-2");
    assert_refused(&joined(&lines), 10, "cycle");
}

#[test]
fn wfst_ar_00048_task_cycle_of_three_is_refused_at_first_task() {
    let mut lines = base_lines();
    lines.insert(11, third_task("Task-2"));
    set_field(&mut lines, 10, "depends", "Task-3");
    // Task-2 depends on Task-1 in the base, which closes the cycle.
    assert_refused(&joined(&lines), 10, "cycle");
}

#[test]
fn wfst_ar_00048_acyclic_chain_of_three_is_accepted() {
    let mut lines = base_lines();
    lines.insert(11, third_task("Task-2"));
    let text = joined(&lines);
    let plan = store::read(&text).unwrap();
    assert_eq!(plan.tasks().len(), 3);
    assert_eq!(store::write(&plan), text);
}

#[test]
fn wfst_ar_00048_cycle_refuses_every_command() {
    let dir = TestDir::with_docs("ar48_workspace");
    let mut lines = base_lines();
    set_field(&mut lines, 10, "depends", "Task-2");
    fs::write(dir.state(), joined(&lines)).unwrap();
    for result in [
        Workspace::for_reading(&dir.app()).and_then(|w| w.load()),
        Workspace::for_change(&dir.app()).and_then(|w| w.load()),
    ] {
        match result {
            Err(StoreError::Format(error)) => assert_eq!(error.line, 10),
            other => panic!("expected a format refusal, got {other:?}"),
        }
    }
}
