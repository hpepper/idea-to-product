//! Story acceptance tests of WFST-STORY-00004, next work, by the tester.
//!
//! Every command runs through the real `planstatemachine` binary, one process per command,
//! the way the orchestrator uses the tool.
//! Requirements, in `devtools/docs/REQUIREMENTS.md`: WFST-AR-00062, WFST-AR-00064,
//! WFST-AR-00065, WFST-AR-00076 to WFST-AR-00080, WFST-FR-00100 to WFST-FR-00110,
//! WFST-FR-00114 to WFST-FR-00116, WFST-FR-00132, WFST-FR-00133, WFST-FR-00191 to
//! WFST-FR-00193, WFST-FR-00199, and the re-check IDs WFST-AR-00157 to WFST-AR-00161,
//! for WFST-STORY-00004-Criterion-1 to Criterion-7 in `devtools/docs/USER_STORIES.md`.
//! WFST-AR-00159 and WFST-AR-00160 replace WFST-AR-00005 and WFST-AR-00063
//! (Change-request-21, product owner answer of 2026-12-03).
//! Each test name starts with the story criterion or requirement ID it verifies.
//! All data is synthetic.

mod cli_support;

use std::cell::Cell;
use std::ffi::OsString;
use std::fs;
use std::process::Command;

use cli_support::App;

/// The application under test, driven only through the binary.
struct Session {
    app: App,
    requests: Cell<u32>,
}

/// The result of one binary run.
struct Run {
    exit: i32,
    stdout: String,
    stderr: String,
}

fn binary(args: &[OsString]) -> Run {
    let output = Command::new(env!("CARGO_BIN_EXE_planstatemachine"))
        .args(args)
        .output()
        .unwrap();
    Run {
        exit: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    }
}

/// Runs the binary with plain arguments and no `--app`.
fn bare(args: &[&str]) -> Run {
    binary(&args.iter().map(OsString::from).collect::<Vec<_>>())
}

impl Session {
    fn new(test: &str) -> Self {
        Self {
            app: App::new(test),
            requests: Cell::new(0),
        }
    }

    fn run(&self, args: &[&str]) -> Run {
        let mut all: Vec<OsString> = args.iter().map(OsString::from).collect();
        all.extend(["--app".into(), self.app.path().into_os_string()]);
        binary(&all)
    }

    /// A read-only command that must be accepted.
    fn read(&self, args: &[&str]) -> String {
        let run = self.run(args);
        assert_eq!(run.exit, 0, "{args:?}: {}", run.stderr);
        assert!(run.stderr.is_empty(), "{args:?}: {}", run.stderr);
        run.stdout
    }

    fn next(&self) -> String {
        self.read(&["next"])
    }

    /// A state-changing command by the given caller with the given request ID.
    fn change_with(&self, caller: &str, request: &str, args: &[&str]) -> String {
        let mut all = args.to_vec();
        all.extend(["--request", request, "--by", caller]);
        let run = self.run(&all);
        assert_eq!(run.exit, 0, "{all:?}: {}", run.stderr);
        assert!(run.stderr.is_empty(), "{all:?}: {}", run.stderr);
        run.stdout
    }

    /// A state-changing command by the planner with a fresh request ID.
    fn change(&self, args: &[&str]) -> String {
        let next = self.requests.get() + 1;
        self.requests.set(next);
        self.change_with("planner", &format!("Story4-{next}"), args)
    }

    /// A command that must be refused with exit status 4 and the exact status,
    /// and that leaves the state file and the status report byte for byte.
    fn refused(&self, args: &[&str], status: &str) -> String {
        let state = fs::read(self.app.state()).ok();
        let report = fs::read(self.app.report()).ok();
        let run = self.run(args);
        assert_eq!(run.exit, 4, "{args:?}: {}", run.stderr);
        assert!(run.stdout.is_empty(), "{args:?}: {}", run.stdout);
        assert!(
            run.stderr.starts_with(&format!("{status}: ")),
            "{args:?}: expected {status}, got {}",
            run.stderr
        );
        assert_eq!(run.stderr.lines().count(), 1, "{args:?}: {}", run.stderr);
        assert_eq!(fs::read(self.app.state()).ok(), state, "{args:?}");
        assert_eq!(fs::read(self.app.report()).ok(), report, "{args:?}");
        run.stderr
    }

    fn requirement(&self, id: &str) {
        self.change(&["req", "status", "--id", id, "--status", "draft"]);
        self.change(&["req", "status", "--id", id, "--status", "approved"]);
    }

    fn story(&self, id: &str, increment: &str, depends: &[&str]) -> String {
        let mut args = vec!["story", "add", "--id", id, "--increment", increment];
        for dependency in depends {
            args.extend(["--depends", dependency]);
        }
        self.change(&args)
    }

    fn task(&self, id: &str, story: &str, increment: &str, depends: &[&str]) -> String {
        let mut args = vec![
            "task",
            "add",
            "--id",
            id,
            "--story",
            story,
            "--kind",
            "story",
            "--increment",
            increment,
            "--done-when",
            "Criterion-1",
        ];
        for dependency in depends {
            args.extend(["--depends", dependency]);
        }
        self.change(&args)
    }

    fn task_to(&self, id: &str, to: &str) -> String {
        self.change(&["task", "state", "--id", id, "--to", to])
    }

    /// Moves a planned task through in progress and verified to done.
    fn finish(&self, id: &str) -> String {
        self.task_to(id, "in-progress");
        self.task_to(id, "verified");
        self.task_to(id, "done")
    }

    fn approve(&self) -> String {
        self.change(&[
            "answer",
            "record",
            "--item",
            "plan",
            "--agent",
            "orchestrator",
            "--question",
            "Approve the plan?",
            "--answer",
            "Approve",
            "--approves-plan",
        ])
    }

    fn accept(&self, story: &str, result: &str) -> String {
        self.change(&["acceptance", "record", "--story", story, "--result", result])
    }

    /// The `State:` value of `story show`.
    fn story_state(&self, story: &str) -> String {
        field(&self.read(&["story", "show", "--id", story]), "State")
    }

    /// Writes an import file into the test directory and returns its path.
    fn import_file(&self, lines: &[&str]) -> String {
        let path = self.app.root.join("import.txt");
        let mut text = lines.join("\n");
        text.push('\n');
        fs::write(&path, text).unwrap();
        path.display().to_string()
    }
}

/// The value of the first line `key: value` of an output.
fn field(output: &str, key: &str) -> String {
    let prefix = format!("{key}: ");
    output
        .lines()
        .find_map(|line| line.strip_prefix(&prefix))
        .unwrap_or_else(|| panic!("no {key} in {output:?}"))
        .to_owned()
}

/// The next-step signals of WFST-FR-00100, each as the start of its line.
const SIGNAL_PREFIXES: [&str; 4] = [
    "Ask product owner: ",
    "Story acceptance: ",
    "Hand off to developer: ",
    "Hand off to tester: ",
];
const BARE_SIGNALS: [&str; 2] = ["Plan waiting", "Plan complete"];
/// The data lines that follow a signal, WFST-FR-00103 to WFST-FR-00109.
const DATA_PREFIXES: [&str; 4] = [
    "Question: ",
    "Re-check: ",
    "Blocked task: ",
    "Blocked story: ",
];
const GATE_PREFIXES: [&str; 2] = ["Story done: ", "Increment done: "];

fn is_signal(line: &str) -> bool {
    BARE_SIGNALS.contains(&line) || SIGNAL_PREFIXES.iter().any(|p| line.starts_with(p))
}

fn is_gate(line: &str) -> bool {
    GATE_PREFIXES.iter().any(|p| line.starts_with(p)) && !line.contains('\t')
}

/// Checks the shape of WFST-AR-00159 after its result line, and of
/// WFST-STORY-00004-Criterion-1 and Criterion-3:
/// zero or more gate lines, one per line, then exactly one signal line, then only its data.
/// Returns the gate lines and the next work answer.
fn split_answer(output: &str) -> (Vec<String>, String) {
    assert!(output.ends_with('\n'), "{output:?}");
    let lines: Vec<&str> = output.lines().collect();
    let signal = lines
        .iter()
        .position(|line| is_signal(line))
        .unwrap_or_else(|| panic!("no signal in {output:?}"));
    for gate in &lines[..signal] {
        assert!(
            is_gate(gate),
            "line before the signal is not a gate line: {gate:?}"
        );
    }
    for data in &lines[signal + 1..] {
        assert!(!is_signal(data), "second signal in {output:?}");
        assert!(!is_gate(data), "gate line after the signal in {output:?}");
        assert!(
            DATA_PREFIXES.iter().any(|p| data.starts_with(p)),
            "line after the signal is not its data: {data:?}"
        );
    }
    let answer: String = lines[signal..]
        .iter()
        .map(|line| format!("{line}\n"))
        .collect();
    (
        lines[..signal]
            .iter()
            .map(|line| (*line).to_owned())
            .collect(),
        answer,
    )
}

/// Undoes the escape of WFST-AR-00065: `\\` to a backslash and `\n` to a line feed.
fn unescape(value: &str) -> String {
    let mut out = String::new();
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('\\') => out.push('\\'),
                Some('n') => out.push('\n'),
                other => panic!("unknown escape \\{other:?} in {value:?}"),
            }
        } else {
            out.push(c);
        }
    }
    out
}

const PLAN_QUESTION_LINE: &str = "Question: none\titem: plan\t\
     text: Approve the plan so that work can start?\toption: approve\toption: reject\t\
     default: approve\n";

// WFST-STORY-00004-Criterion-1, WFST-AR-00159, and WFST-FR-00100 to WFST-FR-00110:
// one plan driven through every branch of the next work.

#[test]
fn wfst_story_00004_criterion_1_every_branch_answers_exactly_one_signal() {
    let s = Session::new("story4_branches");
    // WFST-FR-00104: the plan approval question of an empty plan.
    let expected = format!("Ask product owner: plan approval\n{PLAN_QUESTION_LINE}");
    assert_eq!(s.next(), expected);
    s.requirement("Req-1");
    s.story("Story-1", "Inc-1", &[]);
    s.story("Story-2", "Inc-1", &["Story-1"]);
    s.task("Task-1", "Story-1", "Inc-1", &[]);
    s.task("Task-2", "Story-1", "Inc-1", &["Task-1"]);
    s.task("Task-3", "Story-2", "Inc-1", &["Task-2"]);
    // WFST-FR-00104: the same question for every plan.
    assert_eq!(s.next(), expected);

    // WFST-FR-00100 first branch and WFST-FR-00103: pending questions win over the approval.
    s.change(&[
        "question",
        "add",
        "--id",
        "Q-1",
        "--item",
        "Task-1",
        "--text",
        "Split it?",
        "--option",
        "yes",
        "--option",
        "no",
        "--default",
        "no",
    ]);
    s.change(&[
        "question",
        "add",
        "--id",
        "Q-2",
        "--item",
        "Story-2",
        "--text",
        "Keep it?",
        "--option",
        "yes",
        "--default",
        "yes",
    ]);
    assert_eq!(
        s.next(),
        "Ask product owner: pending questions\n\
         Question: Q-1\titem: Task-1\ttext: Split it?\toption: yes\toption: no\tdefault: no\n\
         Question: Q-2\titem: Story-2\ttext: Keep it?\toption: yes\tdefault: yes\n"
    );
    for (question, item) in [("Q-1", "Task-1"), ("Q-2", "Story-2")] {
        s.change(&[
            "answer",
            "record",
            "--item",
            item,
            "--agent",
            "orchestrator",
            "--question",
            "Asked",
            "--answer",
            "No change",
            "--question-id",
            question,
        ]);
    }
    assert_eq!(s.next(), expected);

    // WFST-FR-00101 and WFST-FR-00107: the first startable task in plan order.
    assert_eq!(s.approve(), "Hand off to developer: Task-1\n");
    assert_eq!(
        s.task_to("Task-1", "in-progress"),
        "Hand off to developer: Task-1\n"
    );
    // WFST-FR-00102: a verified task goes to the tester.
    assert_eq!(
        s.task_to("Task-1", "verified"),
        "Hand off to tester: Task-1\n"
    );
    assert_eq!(
        s.task_to("Task-1", "done"),
        "Hand off to developer: Task-2\n"
    );

    // WFST-FR-00108: Plan waiting names each open task with its wait reason or blocker.
    let output = s.change(&[
        "task",
        "state",
        "--id",
        "Task-2",
        "--to",
        "waiting",
        "--reason",
        "Waits for data",
    ]);
    assert_eq!(
        output,
        "Plan waiting\n\
         Blocked task: Task-2\twaits: Waits for data\n\
         Blocked task: Task-3\tdepends on: Task-2 waiting\n"
    );
    s.task_to("Task-2", "planned");
    s.finish("Task-2");

    // WFST-FR-00100: story acceptance wins over the startable Task-3.
    assert_eq!(s.next(), "Story acceptance: Story-1\n");
    // WFST-FR-00105: the failed acceptance question after the third failed pass.
    assert_eq!(s.accept("Story-1", "failed"), "Story acceptance: Story-1\n");
    assert_eq!(s.accept("Story-1", "failed"), "Story acceptance: Story-1\n");
    assert_eq!(
        s.accept("Story-1", "failed"),
        "Ask product owner: failed acceptance\n\
         Question: none\titem: Story-1\tfailed-passes: 3\t\
         text: Story Story-1 failed acceptance 3 times. How should work continue?\t\
         option: continue\toption: wait\toption: stop\tdefault: continue\n"
    );
    // WFST-FR-00199: the answer about the story resets the passes.
    let output = s.change(&[
        "answer",
        "record",
        "--item",
        "Story-1",
        "--agent",
        "orchestrator",
        "--question",
        "How should work continue?",
        "--answer",
        "continue",
    ]);
    assert_eq!(output, "Story acceptance: Story-1\n");
    assert_eq!(
        field(
            &s.read(&["story", "show", "--id", "Story-1"]),
            "Failed acceptance passes"
        ),
        "0"
    );
    // WFST-FR-00106: the story acceptance answer carries the re-check IDs.
    assert_eq!(
        s.change(&["story", "reopen", "--id", "Story-1", "--recheck", "Req-1"]),
        "Story acceptance: Story-1\nRe-check: Req-1\n"
    );
    // WFST-STORY-00004-Criterion-3 and WFST-FR-00191: the gate line comes first.
    assert_eq!(
        s.accept("Story-1", "passed"),
        "Story done: Story-1\nHand off to developer: Task-3\n"
    );
    assert_eq!(s.finish("Task-3"), "Story acceptance: Story-2\n");
    // WFST-FR-00192 and WFST-FR-00110: Increment done after Story done, then the bare signal.
    assert_eq!(
        s.accept("Story-2", "passed"),
        "Story done: Story-2\nIncrement done: Inc-1\nPlan complete\n"
    );
    assert_eq!(s.next(), "Plan complete\n");
}

/// WFST-FR-00109: a ready story waits for each story dependency that is not done,
/// named with its story state.
#[test]
fn wfst_fr_00109_plan_waiting_names_blocked_story_with_dependency_states() {
    let s = Session::new("story4_blocked_story");
    s.story("Story-1", "Inc-1", &[]);
    s.story("Story-2", "Inc-1", &[]);
    s.story("Story-3", "Inc-1", &["Story-1", "Story-2"]);
    s.task("Task-1", "Story-1", "Inc-1", &[]);
    s.task("Task-2", "Story-2", "Inc-1", &[]);
    s.approve();
    s.change(&[
        "task", "state", "--id", "Task-1", "--to", "waiting", "--reason", "Waits",
    ]);
    s.finish("Task-2");
    // Story-2 is ready and Story-3, with no task, is ready but blocked.
    assert_eq!(s.next(), "Story acceptance: Story-2\n");
    s.accept("Story-2", "passed");
    let state = s.story_state("Story-1");
    assert_eq!(s.story_state("Story-3"), "ready-for-acceptance");
    let output = s.next();
    assert_eq!(
        output,
        format!(
            "Plan waiting\nBlocked task: Task-1\twaits: Waits\n\
             Blocked story: Story-3\tdepends on: Story-1 {state}\n"
        )
    );
    split_answer(&output);
}

/// WFST-FR-00100: each branch wins over every later branch, checked one level at a time
/// on a plan where all branches hold.
#[test]
fn wfst_fr_00100_first_match_order_across_all_branches() {
    let s = Session::new("story4_first_match");
    s.story("Story-1", "Inc-1", &[]);
    s.story("Story-2", "Inc-1", &[]);
    s.story("Story-3", "Inc-1", &[]);
    s.task("Task-1", "Story-1", "Inc-1", &[]);
    s.task("Task-3", "Story-3", "Inc-1", &[]);
    s.approve();
    s.finish("Task-1");
    for _ in 0..3 {
        s.accept("Story-1", "failed");
    }
    s.change(&[
        "answer",
        "record",
        "--item",
        "plan",
        "--agent",
        "orchestrator",
        "--question",
        "Reapprove?",
        "--answer",
        "Yes",
        "--approves-plan",
    ]);
    s.change(&[
        "question",
        "add",
        "--id",
        "Q-1",
        "--item",
        "Task-3",
        "--text",
        "Go?",
        "--option",
        "yes",
        "--default",
        "yes",
    ]);
    // Pending question, then failed acceptance, then story acceptance, then the task.
    assert!(
        s.next()
            .starts_with("Ask product owner: pending questions\n")
    );
    s.change(&[
        "answer",
        "record",
        "--item",
        "Task-3",
        "--agent",
        "orchestrator",
        "--question",
        "Go?",
        "--answer",
        "yes",
        "--question-id",
        "Q-1",
    ]);
    assert!(
        s.next()
            .starts_with("Ask product owner: failed acceptance\n")
    );
    s.change(&[
        "answer",
        "record",
        "--item",
        "Story-1",
        "--agent",
        "orchestrator",
        "--question",
        "Continue?",
        "--answer",
        "continue",
    ]);
    // Story-2 has no task, so it is ready too; Story-1 comes first in plan order.
    assert_eq!(s.next(), "Story acceptance: Story-1\n");
    s.accept("Story-1", "passed");
    assert_eq!(s.next(), "Story acceptance: Story-2\n");
    s.accept("Story-2", "passed");
    assert_eq!(s.next(), "Hand off to developer: Task-3\n");
}

/// WFST-FR-00114 to WFST-FR-00116: increments by first naming story, stories and tasks
/// by increment, then by added order, observed through the next work answer.
#[test]
fn wfst_fr_00114_to_wfst_fr_00116_plan_order_decides_the_next_work() {
    let s = Session::new("story4_plan_order");
    // Inc-2 is named first, so it comes first in plan order.
    s.story("Story-A", "Inc-2", &[]);
    s.story("Story-B", "Inc-1", &[]);
    s.story("Story-C", "Inc-2", &[]);
    s.task("Task-1", "Story-B", "Inc-1", &[]);
    s.task("Task-2", "Story-C", "Inc-2", &[]);
    s.task("Task-3", "Story-A", "Inc-2", &[]);
    s.approve();
    // WFST-FR-00116: Task-2 of Inc-2 before Task-1 of Inc-1, though added later.
    assert_eq!(s.next(), "Hand off to developer: Task-2\n");
    for task in ["Task-1", "Task-2", "Task-3"] {
        s.change(&[
            "task", "state", "--id", task, "--to", "waiting", "--reason", "Hold",
        ]);
    }
    // WFST-FR-00108 in plan order: Task-2, Task-3, then Task-1.
    assert_eq!(
        s.next(),
        "Plan waiting\nBlocked task: Task-2\twaits: Hold\nBlocked task: Task-3\twaits: Hold\n\
         Blocked task: Task-1\twaits: Hold\n"
    );
    for task in ["Task-1", "Task-2", "Task-3"] {
        s.task_to(task, "planned");
        s.finish(task);
    }
    // WFST-FR-00115: Story-A, Story-C of Inc-2, then Story-B of Inc-1.
    assert_eq!(s.next(), "Story acceptance: Story-A\n");
    s.accept("Story-A", "passed");
    assert_eq!(s.next(), "Story acceptance: Story-C\n");
    assert_eq!(
        s.accept("Story-C", "passed"),
        "Story done: Story-C\nIncrement done: Inc-2\nStory acceptance: Story-B\n"
    );
}

// WFST-STORY-00004-Criterion-2: the same state gives the same answer.

fn build_same_plan(s: &Session, caller: &str, prefix: &str) -> String {
    let steps: [&[&str]; 6] = [
        &["story", "add", "--id", "Story-1", "--increment", "Inc-1"],
        &[
            "story",
            "add",
            "--id",
            "Story-2",
            "--increment",
            "Inc-1",
            "--depends",
            "Story-1",
        ],
        &[
            "task",
            "add",
            "--id",
            "Task-1",
            "--story",
            "Story-1",
            "--kind",
            "story",
            "--increment",
            "Inc-1",
        ],
        &[
            "task",
            "add",
            "--id",
            "Task-2",
            "--story",
            "Story-2",
            "--kind",
            "story",
            "--increment",
            "Inc-1",
            "--depends",
            "Task-1",
        ],
        &[
            "answer",
            "record",
            "--item",
            "plan",
            "--agent",
            "orchestrator",
            "--question",
            "Approve?",
            "--answer",
            "Yes",
            "--approves-plan",
        ],
        &[
            "task",
            "state",
            "--id",
            "Task-1",
            "--to",
            "waiting",
            "--reason",
            "Wait for a\\b",
        ],
    ];
    let mut last = String::new();
    for (index, args) in steps.iter().enumerate() {
        last = s.change_with(caller, &format!("{prefix}-{index}"), args);
    }
    last
}

#[test]
fn wfst_story_00004_criterion_2_same_state_gives_the_same_answer() {
    let first = Session::new("story4_same_a");
    let second = Session::new("story4_same_b");
    let last_first = build_same_plan(&first, "planner", "Alpha");
    let last_second = build_same_plan(&second, "orchestrator", "Beta");
    let answer = first.next();
    assert_eq!(answer, last_first, "the change answers what next answers");
    assert_eq!(last_second, last_first, "other callers and request IDs");
    assert_eq!(second.next(), answer);
    // Repeated reads, each in a new process, change nothing.
    let state = fs::read(first.app.state()).unwrap();
    for _ in 0..5 {
        assert_eq!(first.next(), answer);
    }
    assert_eq!(fs::read(first.app.state()).unwrap(), state);
    // A refused command and a replayed request leave the answer as it is.
    first.refused(
        &[
            "task",
            "state",
            "--id",
            "Task-2",
            "--to",
            "done",
            "--request",
            "Probe-1",
            "--by",
            "planner",
        ],
        "409 Conflict",
    );
    assert_eq!(first.next(), answer);
    let replay = first.change_with(
        "planner",
        "Alpha-5",
        &[
            "task",
            "state",
            "--id",
            "Task-1",
            "--to",
            "waiting",
            "--reason",
            "Wait for a\\b",
        ],
    );
    assert_eq!(replay, answer);
    assert_eq!(first.next(), answer);
}

// WFST-STORY-00004-Criterion-4 and WFST-AR-00160: every accepted state-changing command
// answers with its result line, if any, then the gate lines and the next work.

/// The 16 state-changing commands of WFST-AR-00093, in an order that each accepts.
fn every_change_command() -> Vec<Vec<&'static str>> {
    vec![
        vec!["req", "status", "--id", "Req-1", "--status", "draft"],
        vec!["req", "status", "--id", "Req-1", "--status", "approved"],
        vec!["story", "add", "--id", "Story-1", "--increment", "Inc-1"],
        vec!["story", "add", "--id", "Story-2", "--increment", "Inc-1"],
        vec![
            "task",
            "add",
            "--id",
            "Task-1",
            "--story",
            "Story-1",
            "--kind",
            "story",
            "--increment",
            "Inc-1",
        ],
        vec![
            "question",
            "add",
            "--id",
            "Q-1",
            "--item",
            "Task-1",
            "--text",
            "Go?",
            "--option",
            "yes",
            "--default",
            "yes",
        ],
        vec![
            "answer",
            "record",
            "--item",
            "Task-1",
            "--agent",
            "orchestrator",
            "--question",
            "Go?",
            "--answer",
            "yes",
            "--question-id",
            "Q-1",
        ],
        vec![
            "answer",
            "record",
            "--item",
            "plan",
            "--agent",
            "orchestrator",
            "--question",
            "Approve?",
            "--answer",
            "Yes",
            "--approves-plan",
        ],
        vec!["task", "update", "--id", "Task-1", "--covers", "Req-1"],
        vec!["task", "state", "--id", "Task-1", "--to", "in-progress"],
        vec!["task", "state", "--id", "Task-1", "--to", "verified"],
        vec!["task", "state", "--id", "Task-1", "--to", "done"],
        vec![
            "acceptance",
            "record",
            "--story",
            "Story-1",
            "--result",
            "failed",
        ],
        vec!["story", "reopen", "--id", "Story-1", "--recheck", "Req-1"],
        vec!["story", "defer", "--id", "Story-2"],
        vec![
            "acceptance",
            "record",
            "--story",
            "Story-1",
            "--result",
            "passed",
        ],
        vec![
            "story",
            "bring-back",
            "--id",
            "Story-2",
            "--increment",
            "Inc-1",
        ],
        vec!["story", "retire", "--id", "Story-2"],
        vec![
            "finding",
            "record",
            "--agent",
            "tester",
            "--item",
            "Task-1",
            "--location",
            "src/a.rs, fn a",
            "--text",
            "Leak",
        ],
        vec!["finding", "close", "--id", "Finding-1", "--reason", "Fixed"],
        vec!["finding", "reopen", "--id", "Finding-1", "--reason", "Back"],
    ]
}

/// The number of result lines a command writes before the gate lines, WFST-AR-00161:
/// one after `finding record`, `finding close`, `finding reopen`, and `import`, else none.
fn result_line_count(args: &[&str]) -> usize {
    match args[..2] {
        ["finding", _] | ["import", _] => 1,
        _ => 0,
    }
}

#[test]
fn wfst_story_00004_criterion_4_every_change_answers_gates_and_next_work() {
    let s = Session::new("story4_every_change");
    let mut seen = std::collections::BTreeSet::new();
    let mut gates_seen = Vec::new();
    for args in every_change_command() {
        let output = s.change(&args);
        seen.insert(format!("{} {}", args[0], args[1]));
        let skip = result_line_count(&args);
        if skip == 1 {
            assert!(output.starts_with("Finding: "), "{args:?}: {output}");
        }
        let rest: String = output
            .lines()
            .skip(skip)
            .map(|l| format!("{l}\n"))
            .collect();
        let (gates, answer) = split_answer(&rest);
        assert_eq!(
            answer,
            s.next(),
            "{args:?}: the change answers the next work"
        );
        gates_seen.extend(gates);
    }
    // The pass of Story-1 while Story-2 is deferred finishes Story-1 and Inc-1;
    // bringing Story-2 back opens Inc-1 again, and retiring Story-2 finishes Inc-1 again.
    assert_eq!(
        gates_seen,
        [
            "Story done: Story-1",
            "Increment done: Inc-1",
            "Increment done: Inc-1"
        ]
    );
    // The import, on an empty plan.
    let empty = Session::new("story4_every_change_import");
    let file = empty.import_file(&["planstatemachine-state 1", "increment\tid=Inc-1"]);
    let args = ["import", "--file", file.as_str()];
    let output = empty.change(&args);
    assert!(output.starts_with("Imported: "), "{output}");
    seen.insert("import".to_owned());
    let rest: String = output.lines().skip(1).map(|l| format!("{l}\n")).collect();
    let (gates, answer) = split_answer(&rest);
    assert!(gates.is_empty());
    assert_eq!(answer, empty.next());
    assert_eq!(seen.len(), 16, "{seen:?}");
}

/// The result line each command of `every_change_command` must write, as the start of
/// the line: WFST-FR-00164 for a new finding, WFST-FR-00207 after `finding close`, and
/// WFST-FR-00208 after `finding reopen`, each with the finding ID and status.
fn expected_result_start(args: &[&str]) -> Option<&'static str> {
    match args[..2] {
        ["finding", "record"] => Some("Finding: Finding-1\tstatus: open\t"),
        ["finding", "close"] => Some("Finding: Finding-1\tstatus: closed\t"),
        ["finding", "reopen"] => Some("Finding: Finding-1\tstatus: open\t"),
        _ => None,
    }
}

/// WFST-AR-00159, WFST-AR-00160, and WFST-AR-00161, which replace WFST-AR-00005 and
/// WFST-AR-00063: the output of every accepted change is zero or one result line, then the
/// gate lines, then the next work answer, and only `finding record`, `finding close`,
/// `finding reopen`, and `import` write a result line.
#[test]
fn wfst_ar_00159_to_wfst_ar_00161_result_line_then_gates_then_next_work() {
    let s = Session::new("story4_ar_00159_result_line");
    for args in every_change_command() {
        let output = s.change(&args);
        let first = output.lines().next().unwrap_or_default();
        let rest: String = match expected_result_start(&args) {
            Some(start) => {
                assert!(first.starts_with(start), "{args:?}: {output:?}");
                assert!(!is_gate(first) && !is_signal(first), "{args:?}: {output:?}");
                output.lines().skip(1).map(|l| format!("{l}\n")).collect()
            }
            // No result line: the first line is a gate line or the signal.
            None => {
                assert!(is_gate(first) || is_signal(first), "{args:?}: {output:?}");
                output.clone()
            }
        };
        // At most one result line: the rest parses as gate lines and one next work answer.
        let (_, answer) = split_answer(&rest);
        assert_eq!(answer, s.next(), "{args:?}");
    }
    // WFST-FR-00165: the same finding again records nothing and writes one result line
    // with the recorded finding ID and status.
    let again = s.change(&[
        "finding",
        "record",
        "--agent",
        "tester",
        "--item",
        "Task-1",
        "--location",
        "src/a.rs, fn a",
        "--text",
        "Leak",
    ]);
    let first = again.lines().next().unwrap_or_default();
    assert!(
        first.starts_with("Finding: Finding-1\tstatus: open\trecorded: already recorded\t"),
        "{again:?}"
    );
    let rest: String = again.lines().skip(1).map(|l| format!("{l}\n")).collect();
    assert_eq!(split_answer(&rest).1, s.next());
    // WFST-FR-00189 and WFST-FR-00193: the import writes one result line, no gate line,
    // then the next work answer.
    let empty = Session::new("story4_ar_00159_import");
    let file = empty.import_file(&["planstatemachine-state 1", "increment\tid=Inc-1"]);
    let output = empty.change(&["import", "--file", file.as_str()]);
    let expected = format!(
        "Imported: 0 stories, 0 tasks, 0 requirements, 0 answers, 0 questions, 0 findings\n{}",
        empty.next()
    );
    assert_eq!(output, expected);
}

/// WFST-AR-00159 and WFST-AR-00161 for accepted read commands: no result line and no gate
/// line, only the requested data, and `next` writes the next work answer alone.
#[test]
fn wfst_ar_00159_read_commands_write_no_result_or_gate_line() {
    let s = Session::new("story4_ar_00159_reads");
    s.story("Story-1", "Inc-1", &[]);
    s.task("Task-1", "Story-1", "Inc-1", &[]);
    s.approve();
    s.finish("Task-1");
    s.accept("Story-1", "passed");
    // The gate lines of the pass are in the change output only, never in a later read.
    let next = s.next();
    let (gates, answer) = split_answer(&next);
    assert!(gates.is_empty() && answer == next, "{next:?}");
    for args in [
        vec!["task", "show", "--id", "Task-1"],
        vec!["story", "show", "--id", "Story-1"],
        vec!["answer", "find", "--item", "plan"],
        vec!["question", "list"],
        vec!["finding", "list"],
        vec!["revision"],
    ] {
        let output = s.read(&args);
        for line in output.lines() {
            assert!(!is_gate(line), "{args:?}: {output:?}");
            assert!(!is_signal(line), "{args:?}: {output:?}");
            assert!(!line.starts_with("Imported: "), "{args:?}: {output:?}");
        }
    }
}

/// WFST-FR-00132 and WFST-FR-00133: `task show` writes every field of WFST-FR-00009 and
/// `story show` every field of WFST-FR-00025 with the story state, each filled field once.
#[test]
fn wfst_fr_00132_wfst_fr_00133_show_writes_every_field() {
    let s = Session::new("story4_show_fields");
    let file = s.import_file(&[
        "planstatemachine-state 1",
        "increment\tid=Inc-1",
        "requirement\tid=Req-1\tstatus=approved\treplaced-by=",
        "story\tid=Story-0\tincrement=Inc-1\tdepends=\tplacement=active\tacceptance=pending\t\
         failed=0\trecheck=\twaivers=\ttest-files=",
        "story\tid=Story-1\tincrement=Inc-1\tdepends=Story-0\tplacement=active\t\
         acceptance=pending\tfailed=2\trecheck=Req-1\twaivers=Waiver one\t\
         test-files=tests/t.rs",
        "task\tid=Task-0\tstory=Story-0\tkind=story\tincrement=Inc-1\tdepends=\tdone-when=\t\
         covers=\tstate=planned\twait=\tchanged-files=\tchanged-summaries=\tfindings=",
        "task\tid=Task-1\tstory=Story-1\tkind=defect\tincrement=Inc-1\tdepends=Task-0\t\
         done-when=Criterion-1\tcovers=Req-1\tstate=waiting\twait=Wait for answer\t\
         changed-files=src/a.rs\tchanged-summaries=Adds a\tfindings=Major-1 open",
    ]);
    s.change(&["import", "--file", file.as_str()]);
    assert_eq!(
        s.read(&["task", "show", "--id", "Task-1"]),
        "Task: Task-1\nStory: Story-1\nKind: defect\nIncrement: Inc-1\nState: waiting\n\
         Wait reason: Wait for answer\nDepends on: Task-0\nDone when: Criterion-1\n\
         Covers: Req-1\nChanged file: src/a.rs\tsummary: Adds a\n\
         Open review finding: Major-1 open\n"
    );
    assert_eq!(
        s.read(&["story", "show", "--id", "Story-1"]),
        "Story: Story-1\nState: waiting\nIncrement: Inc-1\nDepends on: Story-0\n\
         Acceptance: pending\nFailed acceptance passes: 2\nRe-check: Req-1\n\
         Waiver: Waiver one\nAcceptance test file: tests/t.rs\nTask: Task-1\tstate: waiting\n"
    );
    s.refused(&["task", "show", "--id", "Task-9"], "404 Not Found");
    s.refused(&["story", "show", "--id", "Story-9"], "404 Not Found");
    s.refused(&["task", "show", "--id", "../Task-1"], "400 Bad Request");
}

/// WFST-FR-00193: an import of finished work writes no gate line,
/// and a later change does not raise gate lines for the imported done story.
#[test]
fn wfst_fr_00193_import_of_done_story_writes_no_gate_line() {
    let s = Session::new("story4_import_no_gates");
    let file = s.import_file(&[
        "planstatemachine-state 1",
        "increment\tid=Inc-1",
        "story\tid=Story-1\tincrement=Inc-1\tplacement=active\tacceptance=passed\tfailed=0",
        "task\tid=Task-1\tstory=Story-1\tkind=story\tincrement=Inc-1\tstate=done",
        "answer\tdate=2026-11-01\titem=plan\tagent=orchestrator\tapproves=yes\tquestion=Q\ttext=A",
    ]);
    let output = s.change(&["import", "--file", file.as_str()]);
    assert_eq!(
        output,
        "Imported: 1 stories, 1 tasks, 0 requirements, 1 answers, 0 questions, 0 findings\n\
         Plan complete\n"
    );
    assert_eq!(s.story_state("Story-1"), "done");
    assert_eq!(
        s.change(&["story", "add", "--id", "Story-2", "--increment", "Inc-2"]),
        "Story acceptance: Story-2\n"
    );
}

/// WFST-FR-00192: the not-retired clause and the defer path, through the binary.
#[test]
fn wfst_fr_00192_increment_done_by_retire_and_never_for_an_all_retired_increment() {
    let s = Session::new("story4_increment_gates");
    s.story("Story-1", "Inc-1", &[]);
    s.story("Story-2", "Inc-1", &[]);
    s.story("Story-3", "Inc-2", &[]);
    s.task("Task-2", "Story-2", "Inc-1", &[]);
    s.task("Task-3", "Story-3", "Inc-2", &[]);
    s.approve();
    s.accept("Story-1", "passed");
    // Retiring the last open story of Inc-1 finishes Inc-1 without a Story done line.
    assert_eq!(
        s.change(&["story", "retire", "--id", "Story-2"]),
        "Increment done: Inc-1\nHand off to developer: Task-3\n"
    );
    // Inc-2 holds only a retired story, so it is never reported done.
    let output = s.change(&["story", "retire", "--id", "Story-3"]);
    assert_eq!(output, "Plan complete\n");
}

// WFST-STORY-00004-Criterion-5, WFST-AR-00064, and WFST-FR-00103.

#[test]
fn wfst_story_00004_criterion_5_pending_questions_one_line_each_in_added_order() {
    let s = Session::new("story4_pending");
    s.story("Story-1", "Inc-1", &[]);
    s.task("Task-1", "Story-1", "Inc-1", &[]);
    s.approve();
    for (id, item) in [("Q-3", "Task-1"), ("Q-1", "Story-1"), ("Q-2", "plan")] {
        s.change(&[
            "question",
            "add",
            "--id",
            id,
            "--item",
            item,
            "--text",
            "Which?",
            "--option",
            "a",
            "--option",
            "b",
            "--default",
            "a",
        ]);
    }
    let output = s.next();
    let line = |id: &str, item: &str| {
        format!("Question: {id}\titem: {item}\ttext: Which?\toption: a\toption: b\tdefault: a\n")
    };
    assert_eq!(
        output,
        format!(
            "Ask product owner: pending questions\n{}{}{}",
            line("Q-3", "Task-1"),
            line("Q-1", "Story-1"),
            line("Q-2", "plan")
        )
    );
    let (_, answer) = split_answer(&output);
    assert_eq!(answer.lines().count(), 4);
    let output = s.change(&[
        "answer",
        "record",
        "--item",
        "Story-1",
        "--agent",
        "orchestrator",
        "--question",
        "Which?",
        "--answer",
        "a",
        "--question-id",
        "Q-1",
    ]);
    assert_eq!(
        output,
        format!(
            "Ask product owner: pending questions\n{}{}",
            line("Q-3", "Task-1"),
            line("Q-2", "plan")
        )
    );
}

// WFST-STORY-00004-Criterion-6 and WFST-AR-00065: escaped free text.

/// Free text with a backslash, a typed `\n`, and a fake signal.
const SLASHED: &str = r"C:\new\Hand off to developer: Task-9";
const SLASHED_OUT: &str = r"C:\\new\\Hand off to developer: Task-9";

#[test]
fn wfst_story_00004_criterion_6_answer_text_line_feed_cannot_add_a_line() {
    let s = Session::new("story4_escape_answer");
    s.story("Story-1", "Inc-1", &[]);
    let text = "First\nHand off to developer: Task-9\nPlan complete\\";
    s.change(&[
        "answer",
        "record",
        "--item",
        "Story-1",
        "--agent",
        r"agent\x",
        "--question",
        SLASHED,
        "--answer",
        text,
    ]);
    let found = s.read(&["answer", "find", "--item", "Story-1"]);
    assert_eq!(found.lines().count(), 1, "{found:?}");
    assert_eq!(unescape(&field(&found.replace('\t', "\n"), "text")), text);
    assert_eq!(field(&found.replace('\t', "\n"), "question"), SLASHED_OUT);
    assert_eq!(field(&found.replace('\t', "\n"), "agent"), r"agent\\x");
    split_answer(&s.next());
}

#[test]
fn wfst_story_00004_criterion_6_every_free_text_output_is_escaped() {
    let s = Session::new("story4_escape_all");
    s.story("Story-1", "Inc-1", &[]);
    s.task("Task-1", "Story-1", "Inc-1", &[]);
    s.approve();
    // Wait reason, changed file, summary, and review finding.
    let output = s.change(&[
        "task",
        "state",
        "--id",
        "Task-1",
        "--to",
        "waiting",
        "--reason",
        SLASHED,
        "--changed-file",
        SLASHED,
        "--summary",
        SLASHED,
        "--finding",
        SLASHED,
    ]);
    assert_eq!(
        output,
        format!("Plan waiting\nBlocked task: Task-1\twaits: {SLASHED_OUT}\n")
    );
    split_answer(&output);
    let shown = s.read(&["task", "show", "--id", "Task-1"]);
    assert!(
        shown.contains(&format!("Wait reason: {SLASHED_OUT}\n")),
        "{shown}"
    );
    assert!(
        shown.contains(&format!(
            "Changed file: {SLASHED_OUT}\tsummary: {SLASHED_OUT}\n"
        )),
        "{shown}"
    );
    assert!(
        shown.contains(&format!("Open review finding: {SLASHED_OUT}\n")),
        "{shown}"
    );
    assert_eq!(
        shown.lines().filter(|l| l.starts_with("Hand off")).count(),
        0
    );
    // Question text, option, and default, in the next work and the question list.
    let output = s.change(&[
        "question",
        "add",
        "--id",
        "Q-1",
        "--item",
        "Task-1",
        "--text",
        SLASHED,
        "--option",
        SLASHED,
        "--default",
        SLASHED,
    ]);
    let line = format!(
        "Question: Q-1\titem: Task-1\ttext: {SLASHED_OUT}\toption: {SLASHED_OUT}\t\
         default: {SLASHED_OUT}\n"
    );
    assert_eq!(
        output,
        format!("Ask product owner: pending questions\n{line}")
    );
    assert_eq!(s.read(&["question", "list"]), line);
    // Finding agent, location, text, close reason, and reopen reason.
    let output = s.change(&[
        "finding",
        "record",
        "--agent",
        SLASHED,
        "--item",
        "Task-1",
        "--location",
        SLASHED,
        "--text",
        SLASHED,
    ]);
    assert_eq!(output.lines().count(), 3, "{output:?}");
    s.change(&["finding", "close", "--id", "Finding-1", "--reason", SLASHED]);
    let output = s.change(&[
        "finding",
        "reopen",
        "--id",
        "Finding-1",
        "--reason",
        SLASHED,
    ]);
    assert_eq!(output.lines().count(), 3, "{output:?}");
    let listed = s.read(&["finding", "list"]);
    assert_eq!(listed.lines().count(), 1, "{listed:?}");
    for key in ["location", "agent", "text", "reopened"] {
        assert_eq!(
            field(&listed.replace('\t', "\n"), key),
            SLASHED_OUT,
            "{key}"
        );
    }
    let found = s.read(&["finding", "find", "--location", SLASHED, "--text", SLASHED]);
    assert_eq!(found.lines().count(), 1, "{found:?}");
    // Acceptance test file in story show.
    s.change(&[
        "answer",
        "record",
        "--item",
        "Task-1",
        "--agent",
        "orchestrator",
        "--question",
        "Q",
        "--answer",
        "A",
        "--question-id",
        "Q-1",
    ]);
    s.change(&["task", "state", "--id", "Task-1", "--to", "retired"]);
    s.change(&[
        "acceptance",
        "record",
        "--story",
        "Story-1",
        "--result",
        "failed",
        "--test-file",
        SLASHED,
    ]);
    let shown = s.read(&["story", "show", "--id", "Story-1"]);
    assert!(
        shown.contains(&format!("Acceptance test file: {SLASHED_OUT}\n")),
        "{shown}"
    );
}

/// A waiver comes only from the state file or an import; `story show` escapes it.
#[test]
fn wfst_story_00004_criterion_6_waiver_from_import_is_escaped() {
    let s = Session::new("story4_escape_waiver");
    let file = s.import_file(&[
        "planstatemachine-state 1",
        "increment\tid=Inc-1",
        "story\tid=Story-1\tincrement=Inc-1\tplacement=active\tacceptance=pending\tfailed=0\t\
         waivers=Waiver C:\\\\new\\, second",
    ]);
    s.change(&["import", "--file", file.as_str()]);
    let shown = s.read(&["story", "show", "--id", "Story-1"]);
    assert!(
        shown.contains("Waiver: Waiver C:\\\\new, second\n"),
        "{shown}"
    );
}

/// Security: other line terminators and tabs cannot reach the output,
/// because the tool refuses them in free text with 400.
#[test]
fn wfst_story_00004_criterion_6_other_line_breaks_in_free_text_are_refused() {
    let s = Session::new("story4_line_breaks");
    s.story("Story-1", "Inc-1", &[]);
    s.task("Task-1", "Story-1", "Inc-1", &[]);
    for bad in [
        "a\rb",
        "a\u{85}b",
        "a\u{2028}b",
        "a\u{2029}b",
        "a\u{0b}b",
        "a\u{0c}b",
        "a\tb",
    ] {
        s.refused(
            &[
                "question",
                "add",
                "--id",
                "Q-1",
                "--item",
                "Task-1",
                "--text",
                bad,
                "--default",
                "x",
                "--request",
                "Probe-q",
                "--by",
                "planner",
            ],
            "400 Bad Request",
        );
        s.refused(
            &[
                "task",
                "state",
                "--id",
                "Task-1",
                "--to",
                "waiting",
                "--reason",
                bad,
                "--request",
                "Probe-w",
                "--by",
                "planner",
            ],
            "400 Bad Request",
        );
        s.refused(
            &[
                "answer",
                "record",
                "--item",
                "Task-1",
                "--agent",
                "orchestrator",
                "--question",
                "Q",
                "--answer",
                bad,
                "--request",
                "Probe-a",
                "--by",
                "planner",
            ],
            "400 Bad Request",
        );
    }
}

// WFST-STORY-00004-Criterion-7 and WFST-AR-00076 to WFST-AR-00080, through the binary.

#[test]
fn wfst_story_00004_criterion_7_help_through_the_binary() {
    let full = bare(&["help"]);
    assert_eq!(full.exit, 0, "{}", full.stderr);
    assert!(full.stderr.is_empty());
    for form in [&["--help"][..], &["-h"][..]] {
        assert_eq!(bare(form).stdout, full.stdout, "{form:?}");
    }
    let commands: Vec<&str> = full
        .stdout
        .lines()
        .filter_map(|line| line.trim_start().strip_prefix("planstatemachine "))
        .filter(|rest| !rest.starts_with('-'))
        .collect();
    assert_eq!(commands.len(), 27, "{commands:?}");
    for command in commands {
        let words: Vec<&str> = command
            .split(' ')
            .take_while(|word| !word.starts_with('-') && !word.starts_with('['))
            .collect();
        let mut args = vec!["help"];
        args.extend(&words);
        let one = bare(&args);
        assert_eq!(one.exit, 0, "{args:?}: {}", one.stderr);
        assert!(one.stdout.contains(command), "{args:?}: {}", one.stdout);
        assert!(
            !one.stdout.contains("Exit status"),
            "{args:?}: only the usage"
        );
    }
    let unknown = bare(&["help", "task", "launch"]);
    assert_eq!(unknown.exit, 4);
    assert!(
        unknown.stderr.starts_with("404 Not Found: "),
        "{}",
        unknown.stderr
    );
    for args in [
        &["help", "--app", "x"][..],
        &["version", "--by", "planner"][..],
    ] {
        let run = bare(args);
        assert_eq!(run.exit, 4, "{args:?}");
        assert!(
            run.stderr.starts_with("400 Bad Request: "),
            "{}",
            run.stderr
        );
    }
}

/// Security: `help` with hostile words answers 404 on one line, runs nothing,
/// and creates no file.
#[test]
fn wfst_ar_00078_hostile_help_words_are_not_found_and_run_nothing() {
    let s = Session::new("story4_help_hostile");
    let marker = s.app.root.join("marker");
    let words = [
        "../../etc/passwd".to_owned(),
        format!("$(touch {})", marker.display()),
        format!("; touch {}", marker.display()),
        "<script>alert(1)</script>".to_owned(),
        "line\nNext: injected".to_owned(),
    ];
    for word in &words {
        let run = bare(&["help", word.as_str()]);
        assert_eq!(run.exit, 4, "{word:?}");
        assert!(run.stdout.is_empty());
        assert!(
            run.stderr.starts_with("404 Not Found: "),
            "{word:?}: {}",
            run.stderr
        );
        assert_eq!(run.stderr.lines().count(), 1, "{word:?}: {}", run.stderr);
    }
    assert!(!marker.exists());
}

// Security: wrong-role callers, read-only commands, and safe failure.

#[test]
fn wfst_story_00004_security_wrong_role_and_read_only_flags_leave_next_work() {
    let s = Session::new("story4_roles");
    s.story("Story-1", "Inc-1", &[]);
    s.task("Task-1", "Story-1", "Inc-1", &[]);
    s.approve();
    let answer = s.next();
    for caller in [
        "developer",
        "tester",
        "reviewer",
        "business-analyst",
        "Planner",
    ] {
        s.refused(
            &[
                "task",
                "state",
                "--id",
                "Task-1",
                "--to",
                "in-progress",
                "--request",
                "Probe-r",
                "--by",
                caller,
            ],
            "403 Forbidden",
        );
    }
    s.refused(&["next", "--request", "Probe-n"], "400 Bad Request");
    s.refused(&["next", "--by", "planner"], "400 Bad Request");
    s.refused(&["next", "extra"], "400 Bad Request");
    assert_eq!(s.next(), answer);
}

#[test]
fn wfst_story_00004_security_broken_state_fails_safe_without_internals() {
    let s = Session::new("story4_broken");
    s.story("Story-1", "Inc-1", &[]);
    let text = fs::read_to_string(s.app.state()).unwrap();
    fs::write(
        s.app.state(),
        text.replace("increment\tid=Inc-1", "increment\tid="),
    )
    .unwrap();
    let stderr = s.refused(&["next"], "422 Unprocessable Content");
    for leak in ["panicked", "RUST_BACKTRACE", "src/", ".rs:"] {
        assert!(!stderr.contains(leak), "{leak}: {stderr}");
    }
}

// Re-check WFST-AR-00157 and WFST-AR-00158: the coverage of each approved requirement
// is one line with the covering tasks in plan order.

#[test]
fn wfst_ar_00157_wfst_ar_00158_coverage_line_through_the_binary() {
    let s = Session::new("story4_recheck_coverage");
    s.requirement("Req-1");
    s.requirement("Req-2");
    s.story("Story-A", "Inc-2", &[]);
    s.story("Story-B", "Inc-1", &[]);
    for (task, story, increment) in [
        ("Task-1", "Story-B", "Inc-1"),
        ("Task-2", "Story-A", "Inc-2"),
        ("Task-3", "Story-B", "Inc-1"),
        ("Task-4", "Story-A", "Inc-2"),
    ] {
        s.task(task, story, increment, &[]);
        let mut args = vec!["task", "update", "--id", task, "--covers", "Req-1"];
        if task == "Task-3" {
            args.extend(["--covers", "Req-2"]);
        }
        s.change(&args);
    }
    s.approve();
    s.finish("Task-2");
    let report = s.read(&["report"]);
    assert_eq!(report, fs::read_to_string(s.app.report()).unwrap());
    let lines: Vec<&str> = report
        .lines()
        .filter(|line| line.starts_with("- Req-1:"))
        .collect();
    assert_eq!(lines.len(), 1, "{report}");
    // Inc-2 is named first: Task-2 and Task-4, then Task-1 and Task-3.
    assert!(
        lines[0].ends_with(
            "covering tasks Task-2 done, Task-4 planned, Task-1 planned, Task-3 planned"
        ),
        "{}",
        lines[0]
    );
    let req2: Vec<&str> = report
        .lines()
        .filter(|l| l.starts_with("- Req-2:"))
        .collect();
    assert_eq!(req2.len(), 1, "{report}");
    assert!(
        req2[0].ends_with("covering tasks Task-3 planned"),
        "{}",
        req2[0]
    );
}
