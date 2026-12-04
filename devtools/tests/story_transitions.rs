//! One test per transition of the story state diagram, and one test per story change
//! that WFST-FR-00031, WFST-FR-00080, WFST-FR-00084, WFST-FR-00090, or WFST-FR-00091 refuses.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`: WFST-AR-00141,
//! for WFST-STORY-00007-Criterion-2.
//! The diagram is the story state diagram in `docs/proposed_statemachine_draft.md`,
//! section "Story and increment states"; a completeness test reads the diagram,
//! so a transition added to the diagram without a test fails.
//! Each test name starts with the requirement ID it verifies, and runs tool commands
//! against a saved state file.
//! All data is synthetic.

mod cli_support;

use std::collections::BTreeMap;
use std::fs;

use cli_support::{App, approved_plan};
use devtools::model::StoryState;

use StoryState::{Deferred, Done, InProgress, Planned, ReadyForAcceptance, Retired, Waiting};

const STORY: &str = "Story-1";

/// The derived state of the story, or `None` before the story exists.
fn story_state(app: &App) -> Option<StoryState> {
    if !app.state().exists() {
        return None;
    }
    app.plan().story_state(&STORY.parse().unwrap())
}

fn task_to(app: &App, task: &str, to: &str) {
    let mut args = vec!["task", "state", "--id", task, "--to", to];
    if to == "waiting" {
        args.extend(["--reason", "Synthetic wait reason"]);
    }
    app.change(&args);
}

/// Adds a planned task of the given kind to the story.
fn add_task(app: &App, task: &str, kind: &str) {
    app.change(&[
        "task",
        "add",
        "--id",
        task,
        "--story",
        STORY,
        "--kind",
        kind,
        "--increment",
        "Inc-1",
        "--done-when",
        "Criterion-1",
    ]);
}

/// Imports a state file built from the given records into the empty plan of `app`.
fn import(app: &App, records: &[&str]) {
    let mut text = String::from("planstatemachine-state 1\n");
    for record in records {
        text.push_str(&record.replace(' ', "\t"));
        text.push('\n');
    }
    let file = app.root.join("import.txt");
    fs::write(&file, text).unwrap();
    app.change(&["import", "--file", &file.display().to_string()]);
}

const ACTIVE_STORY: &str =
    "story id=Story-1 increment=Inc-1 placement=active acceptance=pending failed=0";
/// A deferred story has no increment, WFST-AR-00041.
const DEFERRED_STORY: &str = "story id=Story-1 placement=deferred acceptance=pending failed=0";
const PLANNED_TASK: &str = "task id=Task-1 story=Story-1 kind=story increment=Inc-1 state=planned";

// Setups: each brings the story into the source state of a transition or a refusal.
// The story of `approved_plan` holds Task-1 and is planned.

fn nothing(_: &App) {}

fn planned(app: &App) {
    approved_plan(app);
}

fn in_progress(app: &App) {
    approved_plan(app);
    task_to(app, "Task-1", "in-progress");
}

/// In progress with Task-1 verified, so the next task change can finish the story.
fn in_progress_verified(app: &App) {
    in_progress(app);
    task_to(app, "Task-1", "verified");
}

fn waiting(app: &App) {
    approved_plan(app);
    task_to(app, "Task-1", "waiting");
}

/// Waiting with Task-1 done and Task-2 waiting,
/// so that clearing the wait of Task-2 leaves a done and a planned task.
fn waiting_beside_done_task(app: &App) {
    ready(app);
    add_task(app, "Task-2", "story");
    task_to(app, "Task-2", "waiting");
}

fn ready(app: &App) {
    in_progress_verified(app);
    task_to(app, "Task-1", "done");
}

/// Ready for acceptance after one failed acceptance pass.
fn ready_after_failed_pass(app: &App) {
    ready(app);
    app.change(&[
        "acceptance",
        "record",
        "--story",
        STORY,
        "--result",
        "failed",
    ]);
}

fn done(app: &App) {
    ready(app);
    app.change(&[
        "acceptance",
        "record",
        "--story",
        STORY,
        "--result",
        "passed",
    ]);
}

fn deferred(app: &App) {
    approved_plan(app);
    app.change(&["story", "defer", "--id", STORY]);
}

/// A deferred story that still holds a planned task.
/// `story defer` retires every task that is not done, WFST-FR-00020,
/// and a deferred story takes no new task, WFST-FR-00019,
/// so only an imported plan, as the migration brings in, holds such a story.
fn deferred_with_planned_task(app: &App) {
    import(app, &["increment id=Inc-1", DEFERRED_STORY, PLANNED_TASK]);
}

fn retired(app: &App) {
    approved_plan(app);
    app.change(&["story", "retire", "--id", STORY]);
}

/// Ready for acceptance with the only task retired, so a new task is the only task left.
fn ready_with_only_task_retired(app: &App) {
    approved_plan(app);
    retire_only_task(app);
}

/// Done with the only task retired, so a new task is the only task left.
fn done_with_only_task_retired(app: &App) {
    ready_with_only_task_retired(app);
    pass_acceptance(app);
}

// Triggers: each runs the command of one diagram transition.

/// A new story enters the plan with its planned task.
/// `story add` alone gives a story without tasks, which counts as every task done,
/// WFST-FR-00027, so the import adds the story and its task in one command.
fn import_planned_story(app: &App) {
    import(app, &["increment id=Inc-1", ACTIVE_STORY, PLANNED_TASK]);
}

fn import_deferred_story(app: &App) {
    import(app, &[DEFERRED_STORY]);
}

/// A story without tasks counts as every task done, WFST-FR-00027.
fn add_story_without_tasks(app: &App) {
    app.change(&["story", "add", "--id", STORY, "--increment", "Inc-1"]);
}

fn defer_story(app: &App) {
    app.change(&["story", "defer", "--id", STORY]);
}

/// The only task returns to planned, WFST-FR-00013.
fn return_first_task_to_planned(app: &App) {
    task_to(app, "Task-1", "planned");
}

fn retire_waiting_task(app: &App) {
    task_to(app, "Task-2", "retired");
}

fn add_story_task(app: &App) {
    add_task(app, "Task-2", "story");
}

fn bring_back(app: &App) {
    app.change(&["story", "bring-back", "--id", STORY, "--increment", "Inc-1"]);
}

fn retire_story(app: &App) {
    app.change(&["story", "retire", "--id", STORY]);
}

fn start_first_task(app: &App) {
    task_to(app, "Task-1", "in-progress");
}

fn wait_on_last_task(app: &App) {
    task_to(app, "Task-1", "waiting");
}

fn clear_the_wait(app: &App) {
    task_to(app, "Task-2", "planned");
}

fn finish_last_task(app: &App) {
    task_to(app, "Task-1", "done");
}

/// Retired tasks are ignored, so retiring the only task leaves a story without tasks,
/// WFST-FR-00026 and WFST-FR-00027.
fn retire_only_task(app: &App) {
    task_to(app, "Task-1", "retired");
}

fn add_defect_task(app: &App) {
    add_task(app, "Task-2", "defect");
}

fn add_rework_task(app: &App) {
    add_task(app, "Task-2", "rework");
}

fn pass_acceptance(app: &App) {
    app.change(&[
        "acceptance",
        "record",
        "--story",
        STORY,
        "--result",
        "passed",
    ]);
}

/// A shared interface changed, so the planner sets the acceptance back to pending.
fn reopen_acceptance(app: &App) {
    app.change(&["story", "reopen", "--id", STORY, "--recheck", "Req-1"]);
}

/// Runs one transition: the setup must give `from`, and the trigger must give `to`,
/// with the status report kept current.
fn assert_transition(
    test: &str,
    from: Option<StoryState>,
    to: StoryState,
    setup: fn(&App),
    trigger: fn(&App),
) {
    let app = App::new(test);
    setup(&app);
    assert_eq!(story_state(&app), from, "setup of {test}");
    trigger(&app);
    assert_eq!(story_state(&app), Some(to), "{test}");
    app.assert_report_current();
}

/// Generates one test per diagram transition, and the list of transitions the tests cover.
/// `None` stands for the initial pseudo state `[*]` of the diagram.
macro_rules! transition_tests {
    ($($name:ident: $from:expr => $to:expr, $setup:ident, $trigger:ident;)*) => {
        const TRANSITIONS: &[(Option<StoryState>, StoryState)] = &[$(($from, $to)),*];
        $(
            #[test]
            fn $name() {
                assert_transition(stringify!($name), $from, $to, $setup, $trigger);
            }
        )*
    };
}

transition_tests! {
    wfst_ar_00141_new_story_to_planned: None => Planned, nothing, import_planned_story;
    wfst_ar_00141_new_story_to_deferred: None => Deferred, nothing, import_deferred_story;
    wfst_ar_00141_deferred_to_planned: Some(Deferred) => Planned, deferred_with_planned_task, bring_back;
    wfst_ar_00141_deferred_to_retired: Some(Deferred) => Retired, deferred, retire_story;
    wfst_ar_00141_planned_to_in_progress: Some(Planned) => InProgress, planned, start_first_task;
    wfst_ar_00141_in_progress_to_waiting: Some(InProgress) => Waiting, in_progress, wait_on_last_task;
    wfst_ar_00141_waiting_to_in_progress: Some(Waiting) => InProgress, waiting_beside_done_task, clear_the_wait;
    wfst_ar_00141_in_progress_to_ready_for_acceptance: Some(InProgress) => ReadyForAcceptance, in_progress_verified, finish_last_task;
    wfst_ar_00141_planned_to_ready_for_acceptance: Some(Planned) => ReadyForAcceptance, planned, retire_only_task;
    wfst_ar_00141_ready_for_acceptance_to_in_progress: Some(ReadyForAcceptance) => InProgress, ready_after_failed_pass, add_defect_task;
    wfst_ar_00141_ready_for_acceptance_to_done: Some(ReadyForAcceptance) => Done, ready, pass_acceptance;
    wfst_ar_00141_done_to_ready_for_acceptance: Some(Done) => ReadyForAcceptance, done, reopen_acceptance;
    wfst_ar_00141_done_to_in_progress: Some(Done) => InProgress, done, add_rework_task;
    wfst_ar_00141_planned_to_retired: Some(Planned) => Retired, planned, retire_story;
    wfst_ar_00141_in_progress_to_retired: Some(InProgress) => Retired, in_progress, retire_story;
    wfst_ar_00141_waiting_to_retired: Some(Waiting) => Retired, waiting, retire_story;
    wfst_ar_00141_ready_for_acceptance_to_retired: Some(ReadyForAcceptance) => Retired, ready, retire_story;
    wfst_ar_00141_done_to_retired: Some(Done) => Retired, done, retire_story;
    wfst_ar_00141_new_story_to_ready_for_acceptance: None => ReadyForAcceptance, nothing, add_story_without_tasks;
    wfst_ar_00141_deferred_to_ready_for_acceptance: Some(Deferred) => ReadyForAcceptance, deferred, bring_back;
    wfst_ar_00141_planned_to_waiting: Some(Planned) => Waiting, planned, wait_on_last_task;
    wfst_ar_00141_planned_to_deferred: Some(Planned) => Deferred, planned, defer_story;
    wfst_ar_00141_in_progress_to_planned: Some(InProgress) => Planned, in_progress, return_first_task_to_planned;
    wfst_ar_00141_in_progress_to_deferred: Some(InProgress) => Deferred, in_progress, defer_story;
    wfst_ar_00141_waiting_to_planned: Some(Waiting) => Planned, waiting, return_first_task_to_planned;
    wfst_ar_00141_waiting_to_ready_for_acceptance: Some(Waiting) => ReadyForAcceptance, waiting_beside_done_task, retire_waiting_task;
    wfst_ar_00141_waiting_to_deferred: Some(Waiting) => Deferred, waiting, defer_story;
    wfst_ar_00141_ready_for_acceptance_to_planned: Some(ReadyForAcceptance) => Planned, ready_with_only_task_retired, add_story_task;
    wfst_ar_00141_ready_for_acceptance_to_deferred: Some(ReadyForAcceptance) => Deferred, ready, defer_story;
    wfst_ar_00141_done_to_planned: Some(Done) => Planned, done_with_only_task_retired, add_story_task;
    wfst_ar_00141_done_to_deferred: Some(Done) => Deferred, done, defer_story;
}

/// The story changes whose refusals WFST-AR-00141 names, each with its requirement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StoryChange {
    /// WFST-FR-00031.
    Defer,
    /// WFST-FR-00080.
    Retire,
    /// WFST-FR-00084, passed result.
    AcceptPassed,
    /// WFST-FR-00084, failed result.
    AcceptFailed,
    /// WFST-FR-00090.
    Reopen,
    /// WFST-FR-00091.
    BringBack,
}

impl StoryChange {
    fn args(self) -> Vec<&'static str> {
        let mut args = match self {
            Self::Defer => vec!["story", "defer", "--id", STORY],
            Self::Retire => vec!["story", "retire", "--id", STORY],
            Self::AcceptPassed => vec![
                "acceptance",
                "record",
                "--story",
                STORY,
                "--result",
                "passed",
            ],
            Self::AcceptFailed => vec![
                "acceptance",
                "record",
                "--story",
                STORY,
                "--result",
                "failed",
            ],
            Self::Reopen => vec!["story", "reopen", "--id", STORY],
            Self::BringBack => vec!["story", "bring-back", "--id", STORY, "--increment", "Inc-1"],
        };
        args.extend(["--request", "Probe-1"]);
        args
    }

    /// The refusal reason for a story in `state`.
    fn reason(self, state: StoryState) -> String {
        let placement = match state {
            Deferred => "deferred",
            Retired => "retired",
            _ => "active",
        };
        match self {
            Self::Defer | Self::Reopen => format!("story {STORY} is {placement}, not active"),
            Self::Retire => format!("story {STORY} is already retired"),
            Self::AcceptPassed | Self::AcceptFailed => {
                format!("story {STORY} is {state}; an acceptance result needs ready-for-acceptance")
            }
            Self::BringBack => format!("story {STORY} is {placement}, not deferred"),
        }
    }
}

/// The source states in which each change is refused, taken from the requirement text.
fn refused_in(change: StoryChange) -> Vec<StoryState> {
    let every = [
        Planned,
        InProgress,
        Waiting,
        ReadyForAcceptance,
        Done,
        Deferred,
        Retired,
    ];
    match change {
        // WFST-FR-00031: when the story state is deferred or retired.
        StoryChange::Defer => vec![Deferred, Retired],
        // WFST-FR-00080: a story whose state is retired.
        StoryChange::Retire => vec![Retired],
        // WFST-FR-00084: a story whose state is not ready for acceptance.
        StoryChange::AcceptPassed | StoryChange::AcceptFailed => every
            .into_iter()
            .filter(|&state| state != ReadyForAcceptance)
            .collect(),
        // WFST-FR-00090: when the story state is deferred or retired.
        StoryChange::Reopen => vec![Deferred, Retired],
        // WFST-FR-00091: a story that is not deferred.
        StoryChange::BringBack => every
            .into_iter()
            .filter(|&state| state != Deferred)
            .collect(),
    }
}

/// The tool refuses the change with 409, names the reason,
/// and leaves the state file and the status report unchanged.
fn assert_change_refused(test: &str, change: StoryChange, state: StoryState, setup: fn(&App)) {
    let app = App::new(test);
    setup(&app);
    assert_eq!(story_state(&app), Some(state), "setup of {test}");
    let outcome = app.refused(&change.args(), 409);
    assert_eq!(
        outcome.stderr.lines().next().unwrap(),
        format!("409 Conflict: {}", change.reason(state)),
    );
}

/// Generates one test per refused story change, and the list of changes the tests cover.
macro_rules! refusal_tests {
    ($($name:ident: $change:ident in $state:ident, $setup:ident;)*) => {
        const REFUSALS: &[(StoryChange, StoryState)] = &[$((StoryChange::$change, $state)),*];
        $(
            #[test]
            fn $name() {
                assert_change_refused(stringify!($name), StoryChange::$change, $state, $setup);
            }
        )*
    };
}

refusal_tests! {
    wfst_ar_00141_fr_00031_refuses_deferring_deferred: Defer in Deferred, deferred;
    wfst_ar_00141_fr_00031_refuses_deferring_retired: Defer in Retired, retired;
    wfst_ar_00141_fr_00080_refuses_retiring_retired: Retire in Retired, retired;
    wfst_ar_00141_fr_00084_refuses_passed_for_planned: AcceptPassed in Planned, planned;
    wfst_ar_00141_fr_00084_refuses_passed_for_in_progress: AcceptPassed in InProgress, in_progress;
    wfst_ar_00141_fr_00084_refuses_passed_for_waiting: AcceptPassed in Waiting, waiting;
    wfst_ar_00141_fr_00084_refuses_passed_for_done: AcceptPassed in Done, done;
    wfst_ar_00141_fr_00084_refuses_passed_for_deferred: AcceptPassed in Deferred, deferred;
    wfst_ar_00141_fr_00084_refuses_passed_for_retired: AcceptPassed in Retired, retired;
    wfst_ar_00141_fr_00084_refuses_failed_for_planned: AcceptFailed in Planned, planned;
    wfst_ar_00141_fr_00084_refuses_failed_for_in_progress: AcceptFailed in InProgress, in_progress;
    wfst_ar_00141_fr_00084_refuses_failed_for_waiting: AcceptFailed in Waiting, waiting;
    wfst_ar_00141_fr_00084_refuses_failed_for_done: AcceptFailed in Done, done;
    wfst_ar_00141_fr_00084_refuses_failed_for_deferred: AcceptFailed in Deferred, deferred;
    wfst_ar_00141_fr_00084_refuses_failed_for_retired: AcceptFailed in Retired, retired;
    wfst_ar_00141_fr_00090_refuses_reopening_deferred: Reopen in Deferred, deferred;
    wfst_ar_00141_fr_00090_refuses_reopening_retired: Reopen in Retired, retired;
    wfst_ar_00141_fr_00091_refuses_bringing_back_planned: BringBack in Planned, planned;
    wfst_ar_00141_fr_00091_refuses_bringing_back_in_progress: BringBack in InProgress, in_progress;
    wfst_ar_00141_fr_00091_refuses_bringing_back_waiting: BringBack in Waiting, waiting;
    wfst_ar_00141_fr_00091_refuses_bringing_back_ready_for_acceptance: BringBack in ReadyForAcceptance, ready;
    wfst_ar_00141_fr_00091_refuses_bringing_back_done: BringBack in Done, done;
    wfst_ar_00141_fr_00091_refuses_bringing_back_retired: BringBack in Retired, retired;
}

/// The transitions of the story state diagram, read from the draft.
/// `None` stands for the initial pseudo state `[*]`.
fn diagram_transitions() -> Vec<(Option<StoryState>, StoryState)> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/docs/proposed_statemachine_draft.md"
    );
    let draft = fs::read_to_string(path).unwrap();
    let section = draft
        .split_once("\n## Story and increment states\n")
        .expect("story state section in the draft")
        .1;
    let diagram = section
        .split_once("```mermaid\n")
        .and_then(|(_, rest)| rest.split_once("\n```"))
        .expect("story state diagram in the draft")
        .0;

    let mut aliases = BTreeMap::new();
    let mut transitions = Vec::new();
    for line in diagram.lines().map(str::trim) {
        if let Some(declaration) = line.strip_prefix("state \"") {
            let (label, alias) = declaration.split_once("\" as ").unwrap();
            let state = match label {
                "planned" => Planned,
                "in progress" => InProgress,
                "waiting" => Waiting,
                "ready for acceptance" => ReadyForAcceptance,
                "done" => Done,
                "deferred" => Deferred,
                "retired" => Retired,
                other => panic!("unknown story state {other:?} in the diagram"),
            };
            aliases.insert(alias.to_owned(), state);
        } else if let Some((from, rest)) = line.split_once(" --> ") {
            let to = rest.split_once(':').map_or(rest, |(to, _)| to).trim();
            let state = |alias: &str| {
                *aliases
                    .get(alias)
                    .unwrap_or_else(|| panic!("undeclared state {alias:?} in the diagram"))
            };
            let from = (from != "[*]").then(|| state(from));
            transitions.push((from, state(to)));
        }
    }
    transitions
}

/// A transition added to the diagram without its test, a test without a diagram
/// transition, or a transition listed twice fails here.
#[test]
fn wfst_ar_00141_every_diagram_transition_has_exactly_one_test() {
    let diagram = diagram_transitions();
    assert_eq!(diagram.len(), 31, "diagram transitions: {diagram:?}");
    for &transition in &diagram {
        let tests = TRANSITIONS
            .iter()
            .filter(|&&listed| listed == transition)
            .count();
        assert_eq!(tests, 1, "{transition:?} has {tests} tests");
    }
    for &listed in TRANSITIONS {
        assert!(
            diagram.contains(&listed),
            "{listed:?} is not in the diagram"
        );
    }
    assert_eq!(TRANSITIONS.len(), diagram.len());
}

/// A refused change of the requirement text without its test,
/// or a test of a change the text does not refuse, fails here.
#[test]
fn wfst_ar_00141_every_refused_story_change_has_exactly_one_test() {
    let changes = [
        StoryChange::Defer,
        StoryChange::Retire,
        StoryChange::AcceptPassed,
        StoryChange::AcceptFailed,
        StoryChange::Reopen,
        StoryChange::BringBack,
    ];
    let mut expected = Vec::new();
    for change in changes {
        for state in refused_in(change) {
            expected.push((change, state));
            let tests = REFUSALS
                .iter()
                .filter(|&&listed| listed == (change, state))
                .count();
            assert_eq!(tests, 1, "{change:?} in {state} has {tests} tests");
        }
    }
    for listed in REFUSALS {
        assert!(
            expected.contains(listed),
            "{listed:?} is not refused by the requirements"
        );
    }
    assert_eq!(REFUSALS.len(), 23);
}
