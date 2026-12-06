//! Tester cases of Task-12 for WFST-STORY-00007-Criterion-2, story and requirement part.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`: WFST-TR-00141, over the story state
//! diagram of `docs/proposed_statemachine_draft.md` and the refusals of WFST-FR-00031,
//! WFST-FR-00080, WFST-FR-00084, WFST-FR-00090, and WFST-FR-00091.
//! The developer tests run the command in process and derive the story state through the
//! library; these cases run the real binary, read the state from `story show`,
//! and name states with the literal words of the diagram labels.
//! The refusal matrix covers every story change in every story state, so a refusal that is
//! missing or broader than the requirement text fails here.
//! WFST-TR-00142 has its command line matrix in `requirement_status_rules.rs`.
//! Each test name starts with the requirement ID it verifies.
//! All data is synthetic.

mod cli_support;

use std::cell::Cell;
use std::fs;
use std::process::Command;

use cli_support::{App, approved_plan, tree};

const STORY: &str = "Story-1";

/// The story states of WFST-FR-00026, as the command line writes them.
const STATES: [&str; 7] = [
    "planned",
    "in-progress",
    "waiting",
    "ready-for-acceptance",
    "done",
    "deferred",
    "retired",
];

/// The result of one binary run.
struct Run {
    exit: Option<i32>,
    stdout: String,
    stderr: String,
}

/// The application under test, driven through the real binary after its setup.
struct Session {
    app: App,
    requests: Cell<u32>,
}

impl Session {
    fn new(test: &str) -> Self {
        Self {
            app: App::new(test),
            requests: Cell::new(0),
        }
    }

    fn run(&self, args: &[&str]) -> Run {
        let app_arg = self.app.app_arg();
        let output = Command::new(env!("CARGO_BIN_EXE_planstatemachine"))
            .current_dir(&self.app.root)
            .args(args)
            .args(["--app", &app_arg])
            .output()
            .unwrap();
        Run {
            exit: output.status.code(),
            stdout: String::from_utf8(output.stdout).unwrap(),
            stderr: String::from_utf8(output.stderr).unwrap(),
        }
    }

    /// The change command `args` with a fresh request ID and the caller.
    fn change_args<'a>(&self, args: &[&'a str], request: &'a str) -> Vec<&'a str> {
        let mut all = args.to_vec();
        all.extend(["--request", request, "--by", "planner"]);
        all
    }

    /// Runs a change that must be accepted.
    fn change(&self, args: &[&str]) {
        let next = self.requests.get() + 1;
        self.requests.set(next);
        let request = format!("Tester-{next}");
        let run = self.run(&self.change_args(args, &request));
        assert_eq!(run.exit, Some(0), "{args:?}: {}", run.stderr);
    }

    /// The `story show` lines of Story-1, or `None` while the story does not exist.
    fn show(&self) -> Option<String> {
        let run = self.run(&["story", "show", "--id", STORY]);
        match run.exit {
            Some(0) => Some(run.stdout),
            Some(4) if run.stderr.starts_with("404 Not Found: ") => None,
            other => panic!("story show exited {other:?}: {}", run.stderr),
        }
    }

    fn field(&self, name: &str) -> Vec<String> {
        let shown = self.show().expect("Story-1 exists");
        let prefix = format!("{name}: ");
        shown
            .lines()
            .filter_map(|line| line.strip_prefix(&prefix))
            .map(str::to_owned)
            .collect()
    }

    /// The state that `story show` reports, `[*]` before the story exists.
    fn state(&self) -> String {
        match self.show() {
            None => "[*]".to_owned(),
            Some(_) => self.field("State").remove(0),
        }
    }

    fn task_state(&self, task: &str) -> String {
        let run = self.run(&["task", "show", "--id", task]);
        assert_eq!(run.exit, Some(0), "{}", run.stderr);
        run.stdout
            .lines()
            .find_map(|line| line.strip_prefix("State: "))
            .unwrap()
            .to_owned()
    }

    fn snapshot(&self) -> Vec<(String, Option<Vec<u8>>)> {
        tree(&self.app.root)
            .into_iter()
            .map(|entry| {
                let content = fs::read(self.app.root.join(&entry)).ok();
                (entry, content)
            })
            .collect()
    }

    fn task_to(&self, task: &str, to: &str) {
        let mut args = vec!["task", "state", "--id", task, "--to", to];
        if to == "waiting" {
            args.extend(["--reason", "Synthetic wait reason"]);
        }
        self.change(&args);
    }

    fn add_task(&self, task: &str, kind: &str) {
        self.change(&[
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

    fn import(&self, records: &[&str]) {
        let mut text = String::from("planstatemachine-state 1\n");
        for record in records {
            text.push_str(&record.replace(' ', "\t"));
            text.push('\n');
        }
        let file = self.app.root.join("import.txt");
        fs::write(&file, text).unwrap();
        self.change(&["import", "--file", &file.display().to_string()]);
    }
}

/// Brings Story-1 into `state` with accepted commands.
/// Every setup starts from the approved plan, where Story-1 holds the planned Task-1.
fn reach(session: &Session, state: &str) {
    approved_plan(&session.app);
    match state {
        "planned" => {}
        "in-progress" => session.task_to("Task-1", "in-progress"),
        "waiting" => session.task_to("Task-1", "waiting"),
        "ready-for-acceptance" | "done" => {
            for to in ["in-progress", "verified", "done"] {
                session.task_to("Task-1", to);
            }
            if state == "done" {
                session.change(&[
                    "acceptance",
                    "record",
                    "--story",
                    STORY,
                    "--result",
                    "passed",
                ]);
            }
        }
        "deferred" => session.change(&["story", "defer", "--id", STORY]),
        "retired" => session.change(&["story", "retire", "--id", STORY]),
        other => panic!("no setup for {other}"),
    }
    assert_eq!(session.state(), state, "setup");
}

const ACTIVE_STORY: &str =
    "story id=Story-1 increment=Inc-1 placement=active acceptance=pending failed=0";
const DEFERRED_STORY: &str = "story id=Story-1 placement=deferred acceptance=pending failed=0";
const PLANNED_TASK: &str = "task id=Task-1 story=Story-1 kind=story increment=Inc-1 state=planned";

/// One diagram arrow: the setup reaches `from`, the trigger must give `to`,
/// and `check` verifies the story rule that the trigger applies.
struct Arrow {
    from: &'static str,
    to: &'static str,
    setup: fn(&Session),
    trigger: fn(&Session),
    check: fn(&Session),
}

fn none(_: &Session) {}

fn retire_story(session: &Session) {
    session.change(&["story", "retire", "--id", STORY]);
}

fn defer_story(session: &Session) {
    session.change(&["story", "defer", "--id", STORY]);
}

fn bring_back(session: &Session) {
    session.change(&["story", "bring-back", "--id", STORY, "--increment", "Inc-1"]);
}

/// WFST-FR-00034 and WFST-FR-00033: no task that is not done stays active.
fn tasks_not_done_retired(session: &Session) {
    for task in ["Task-1", "Task-2"] {
        let run = session.run(&["task", "show", "--id", task]);
        if run.exit == Some(0) {
            let state = session.task_state(task);
            assert!(state == "done" || state == "retired", "{task} is {state}");
        }
    }
}

/// WFST-FR-00020 and WFST-FR-00085.
fn deferred_rules(session: &Session) {
    tasks_not_done_retired(session);
    assert_eq!(session.field("Increment"), ["none"]);
}

/// WFST-FR-00087 and WFST-FR-00088.
fn brought_back_rules(session: &Session) {
    assert_eq!(session.field("Increment"), ["Inc-1"]);
    assert_eq!(session.field("Acceptance"), ["pending"]);
}

/// WFST-FR-00081.
fn acceptance_pending(session: &Session) {
    assert_eq!(session.field("Acceptance"), ["pending"]);
}

fn acceptance_passed(session: &Session) {
    assert_eq!(session.field("Acceptance"), ["passed"]);
}

/// WFST-FR-00083: the re-check IDs the planner names are stored.
fn reopened_rules(session: &Session) {
    acceptance_pending(session);
    assert_eq!(session.field("Re-check"), ["Req-1"]);
}

fn planned(session: &Session) {
    reach(session, "planned");
}

fn in_progress(session: &Session) {
    reach(session, "in-progress");
}

fn waiting(session: &Session) {
    reach(session, "waiting");
}

fn ready(session: &Session) {
    reach(session, "ready-for-acceptance");
}

fn done(session: &Session) {
    reach(session, "done");
}

fn deferred(session: &Session) {
    reach(session, "deferred");
}

/// Ready for acceptance after a failed pass, so a defect task follows a failed acceptance.
fn ready_after_failed_pass(session: &Session) {
    ready(session);
    session.change(&[
        "acceptance",
        "record",
        "--story",
        STORY,
        "--result",
        "failed",
    ]);
    assert_eq!(session.field("Failed acceptance passes"), ["1"]);
}

/// Task-1 done and Task-2 waiting.
fn waiting_beside_done(session: &Session) {
    ready(session);
    session.add_task("Task-2", "story");
    session.task_to("Task-2", "waiting");
}

/// Two planned tasks, so one task waiting leaves the other planned.
fn planned_with_two_tasks(session: &Session) {
    planned(session);
    session.add_task("Task-2", "story");
}

fn ready_with_only_task_retired(session: &Session) {
    planned(session);
    session.task_to("Task-1", "retired");
}

fn done_with_only_task_retired(session: &Session) {
    ready_with_only_task_retired(session);
    session.change(&[
        "acceptance",
        "record",
        "--story",
        STORY,
        "--result",
        "passed",
    ]);
}

fn in_progress_verified(session: &Session) {
    in_progress(session);
    session.task_to("Task-1", "verified");
}

/// The 31 arrows of the story state diagram, with a trigger chosen from each arrow label.
fn arrows() -> Vec<Arrow> {
    vec![
        Arrow {
            from: "[*]",
            to: "planned",
            setup: none,
            trigger: |s| s.import(&["increment id=Inc-1", ACTIVE_STORY, PLANNED_TASK]),
            check: |s| assert_eq!(s.task_state("Task-1"), "planned"),
        },
        Arrow {
            from: "[*]",
            to: "ready-for-acceptance",
            setup: none,
            trigger: |s| s.change(&["story", "add", "--id", STORY, "--increment", "Inc-1"]),
            check: acceptance_pending,
        },
        Arrow {
            from: "[*]",
            to: "deferred",
            setup: none,
            trigger: |s| s.import(&[DEFERRED_STORY]),
            check: |s| assert_eq!(s.field("Increment"), ["none"]),
        },
        Arrow {
            from: "deferred",
            to: "planned",
            setup: |s| s.import(&["increment id=Inc-1", DEFERRED_STORY, PLANNED_TASK]),
            trigger: bring_back,
            check: brought_back_rules,
        },
        Arrow {
            from: "deferred",
            to: "ready-for-acceptance",
            setup: deferred,
            trigger: bring_back,
            check: brought_back_rules,
        },
        Arrow {
            from: "deferred",
            to: "retired",
            setup: deferred,
            trigger: retire_story,
            check: tasks_not_done_retired,
        },
        // Label: a task starts, or one of two or more tasks waits; the second branch here,
        // the first is covered by the developer test.
        Arrow {
            from: "planned",
            to: "in-progress",
            setup: planned_with_two_tasks,
            trigger: |s| s.task_to("Task-1", "waiting"),
            check: |s| assert_eq!(s.task_state("Task-2"), "planned"),
        },
        Arrow {
            from: "planned",
            to: "waiting",
            setup: planned,
            trigger: |s| s.task_to("Task-1", "waiting"),
            check: none,
        },
        Arrow {
            from: "planned",
            to: "ready-for-acceptance",
            setup: planned,
            trigger: |s| s.task_to("Task-1", "retired"),
            check: acceptance_pending,
        },
        Arrow {
            from: "planned",
            to: "deferred",
            setup: planned,
            trigger: defer_story,
            check: deferred_rules,
        },
        Arrow {
            from: "planned",
            to: "retired",
            setup: planned,
            trigger: retire_story,
            check: tasks_not_done_retired,
        },
        // Label: a task returns to planned or is retired; the retired branch here.
        Arrow {
            from: "in-progress",
            to: "planned",
            setup: |s| {
                planned_with_two_tasks(s);
                s.task_to("Task-1", "in-progress");
            },
            trigger: |s| s.task_to("Task-1", "retired"),
            check: |s| assert_eq!(s.task_state("Task-2"), "planned"),
        },
        Arrow {
            from: "in-progress",
            to: "waiting",
            setup: in_progress,
            trigger: |s| s.task_to("Task-1", "waiting"),
            check: none,
        },
        Arrow {
            from: "in-progress",
            to: "ready-for-acceptance",
            setup: in_progress_verified,
            trigger: |s| s.task_to("Task-1", "done"),
            check: acceptance_pending,
        },
        Arrow {
            from: "in-progress",
            to: "deferred",
            setup: in_progress,
            trigger: defer_story,
            check: deferred_rules,
        },
        Arrow {
            from: "in-progress",
            to: "retired",
            setup: in_progress,
            trigger: retire_story,
            check: tasks_not_done_retired,
        },
        Arrow {
            from: "waiting",
            to: "planned",
            setup: waiting,
            trigger: |s| s.task_to("Task-1", "planned"),
            check: none,
        },
        // Label: a wait is cleared beside a done or waiting task, or a task is added;
        // the added task branch here.
        Arrow {
            from: "waiting",
            to: "in-progress",
            setup: waiting,
            trigger: |s| s.add_task("Task-2", "story"),
            check: acceptance_pending,
        },
        Arrow {
            from: "waiting",
            to: "ready-for-acceptance",
            setup: waiting_beside_done,
            trigger: |s| s.task_to("Task-2", "retired"),
            check: acceptance_pending,
        },
        Arrow {
            from: "waiting",
            to: "deferred",
            setup: waiting,
            trigger: defer_story,
            check: deferred_rules,
        },
        Arrow {
            from: "waiting",
            to: "retired",
            setup: waiting,
            trigger: retire_story,
            check: tasks_not_done_retired,
        },
        Arrow {
            from: "ready-for-acceptance",
            to: "planned",
            setup: ready_with_only_task_retired,
            trigger: |s| s.add_task("Task-2", "story"),
            check: acceptance_pending,
        },
        Arrow {
            from: "ready-for-acceptance",
            to: "in-progress",
            setup: ready_after_failed_pass,
            trigger: |s| s.add_task("Task-2", "defect"),
            check: acceptance_pending,
        },
        Arrow {
            from: "ready-for-acceptance",
            to: "done",
            setup: ready,
            trigger: |s| {
                s.change(&[
                    "acceptance",
                    "record",
                    "--story",
                    STORY,
                    "--result",
                    "passed",
                ]);
            },
            check: acceptance_passed,
        },
        Arrow {
            from: "ready-for-acceptance",
            to: "deferred",
            setup: ready,
            trigger: defer_story,
            check: deferred_rules,
        },
        Arrow {
            from: "ready-for-acceptance",
            to: "retired",
            setup: ready,
            trigger: retire_story,
            check: tasks_not_done_retired,
        },
        Arrow {
            from: "done",
            to: "planned",
            setup: done_with_only_task_retired,
            trigger: |s| s.add_task("Task-2", "rework"),
            check: acceptance_pending,
        },
        Arrow {
            from: "done",
            to: "ready-for-acceptance",
            setup: done,
            trigger: |s| s.change(&["story", "reopen", "--id", STORY, "--recheck", "Req-1"]),
            check: reopened_rules,
        },
        Arrow {
            from: "done",
            to: "in-progress",
            setup: done,
            trigger: |s| s.add_task("Task-2", "defect"),
            check: acceptance_pending,
        },
        Arrow {
            from: "done",
            to: "deferred",
            setup: done,
            trigger: defer_story,
            check: deferred_rules,
        },
        Arrow {
            from: "done",
            to: "retired",
            setup: done,
            trigger: retire_story,
            check: tasks_not_done_retired,
        },
    ]
}

/// The arrows of the story state diagram, as pairs of command line state words,
/// read without the library: each label word is joined with `-`.
fn diagram_arrows() -> Vec<(String, String)> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/docs/proposed_statemachine_draft.md"
    );
    let draft = fs::read_to_string(path).unwrap();
    let section = draft
        .split("\n## ")
        .find(|section| section.starts_with("Story and increment states\n"))
        .expect("story state section");
    let body = section.split("```mermaid").nth(1).expect("diagram");
    let body = body.split("```").next().unwrap();
    let mut aliases = Vec::new();
    let mut arrows = Vec::new();
    for line in body.lines().map(str::trim) {
        if let Some(rest) = line.strip_prefix("state \"") {
            let (label, alias) = rest.split_once("\" as ").unwrap();
            aliases.push((alias.trim().to_owned(), label.replace(' ', "-")));
        } else if let Some((from, rest)) = line.split_once("-->") {
            let to = rest.split(':').next().unwrap().trim();
            let word = |alias: &str| {
                if alias == "[*]" {
                    return "[*]".to_owned();
                }
                aliases
                    .iter()
                    .find(|(known, _)| known == alias)
                    .unwrap_or_else(|| panic!("undeclared {alias}"))
                    .1
                    .clone()
            };
            arrows.push((word(from.trim()), word(to)));
        }
    }
    arrows
}

/// WFST-TR-00141: every diagram arrow has exactly one tester scenario, and each diagram
/// state word is a state of WFST-FR-00026.
#[test]
fn wfst_tr_00141_tester_every_diagram_arrow_has_one_scenario() {
    let diagram = diagram_arrows();
    assert_eq!(diagram.len(), 31);
    let scenarios: Vec<(String, String)> = arrows()
        .iter()
        .map(|arrow| (arrow.from.to_owned(), arrow.to.to_owned()))
        .collect();
    for pair in &diagram {
        assert!(
            pair.0 == "[*]" || STATES.contains(&pair.0.as_str()),
            "{pair:?}"
        );
        assert!(STATES.contains(&pair.1.as_str()), "{pair:?}");
        let count = scenarios.iter().filter(|listed| *listed == pair).count();
        assert_eq!(count, 1, "{pair:?} has {count} scenarios");
    }
    assert_eq!(scenarios.len(), diagram.len());
}

/// WFST-TR-00141: each diagram arrow, through the real binary, with the state read from
/// `story show`, the status report kept current, and the story rule of the trigger applied.
#[test]
fn wfst_tr_00141_tester_each_diagram_arrow_through_the_binary() {
    for (index, arrow) in arrows().into_iter().enumerate() {
        let name = format!("t12-arrow-{index}");
        let session = Session::new(&name);
        (arrow.setup)(&session);
        assert_eq!(
            session.state(),
            arrow.from,
            "setup of {} -> {}",
            arrow.from,
            arrow.to
        );
        (arrow.trigger)(&session);
        assert_eq!(session.state(), arrow.to, "{} -> {}", arrow.from, arrow.to);
        (arrow.check)(&session);
        session.app.assert_report_current();
    }
}

/// The story changes whose refusals WFST-TR-00141 names, as command words.
const CHANGES: [&str; 6] = [
    "defer",
    "retire",
    "accept-passed",
    "accept-failed",
    "reopen",
    "bring-back",
];

/// The command of a story change, well formed so that only a state rule can refuse it.
fn change_command(change: &str) -> Vec<&'static str> {
    match change {
        "defer" => vec!["story", "defer", "--id", STORY],
        "retire" => vec!["story", "retire", "--id", STORY],
        "accept-passed" => vec![
            "acceptance",
            "record",
            "--story",
            STORY,
            "--result",
            "passed",
        ],
        "accept-failed" => vec![
            "acceptance",
            "record",
            "--story",
            STORY,
            "--result",
            "failed",
        ],
        "reopen" => vec!["story", "reopen", "--id", STORY, "--recheck", "Req-1"],
        "bring-back" => vec!["story", "bring-back", "--id", STORY, "--increment", "Inc-1"],
        other => panic!("unknown change {other}"),
    }
}

/// Whether the requirement text refuses `change` in `state`, written from the text:
/// WFST-FR-00031 deferred or retired; WFST-FR-00080 retired; WFST-FR-00084 not ready for
/// acceptance; WFST-FR-00090 deferred or retired; WFST-FR-00091 not deferred.
fn refused_by_text(change: &str, state: &str) -> bool {
    match change {
        "defer" | "reopen" => matches!(state, "deferred" | "retired"),
        "retire" => state == "retired",
        "accept-passed" | "accept-failed" => state != "ready-for-acceptance",
        "bring-back" => state != "deferred",
        other => panic!("unknown change {other}"),
    }
}

/// WFST-TR-00141 with WFST-FR-00031, WFST-FR-00080, WFST-FR-00084, WFST-FR-00090, and
/// WFST-FR-00091: each of the 42 pairs of a story change and a story state.
/// A refused pair exits 4 with 409, names the story, and leaves every file and the story
/// state unchanged; a pair the text does not refuse is accepted, so no refusal is broader
/// than its requirement.
#[test]
fn wfst_tr_00141_tester_story_change_matrix_through_the_binary() {
    let mut refused = 0;
    for change in CHANGES {
        for state in STATES {
            let session = Session::new(&format!("t12-{change}-{state}"));
            reach(&session, state);
            let args = change_command(change);
            let args = session.change_args(&args, "Probe-1");
            let before = session.snapshot();
            let run = session.run(&args);
            if refused_by_text(change, state) {
                refused += 1;
                assert_eq!(run.exit, Some(4), "{change} in {state}: {}", run.stderr);
                assert!(run.stdout.is_empty(), "{change} in {state}: {}", run.stdout);
                let first = run.stderr.lines().next().unwrap_or_default();
                assert!(
                    first.starts_with("409 Conflict: "),
                    "{change} in {state}: {first}"
                );
                assert!(first.contains(STORY), "{change} in {state}: {first}");
                assert_eq!(
                    session.snapshot(),
                    before,
                    "{change} in {state} changed a file"
                );
                assert_eq!(session.state(), state);
            } else {
                assert_eq!(run.exit, Some(0), "{change} in {state}: {}", run.stderr);
            }
        }
    }
    assert_eq!(refused, 23);
}

/// WFST-FR-00084: the refusal of an acceptance result names the current story state,
/// so the reader sees why the result was refused.
#[test]
fn wfst_tr_00141_tester_fr_00084_refusal_names_the_state() {
    for state in STATES
        .iter()
        .filter(|state| **state != "ready-for-acceptance")
    {
        let session = Session::new(&format!("t12-reason-{state}"));
        reach(&session, state);
        let args = session.change_args(&change_command("accept-passed"), "Probe-1");
        let run = session.run(&args);
        let first = run.stderr.lines().next().unwrap_or_default();
        assert!(first.contains(state), "{state}: {first}");
    }
}

/// Security: hostile story IDs in each refused-change command are refused before any
/// state rule and leave every file unchanged.
#[test]
fn wfst_tr_00141_tester_hostile_story_ids_are_refused_without_change() {
    let hostile = [
        "../Story-1",
        "Story-1;rm -rf x",
        "Story-1$(id)",
        "<script>Story-1</script>",
        "Story-1' OR '1'='1",
        "",
    ];
    let session = Session::new("t12-hostile");
    reach(&session, "deferred");
    for id in hostile {
        for change in CHANGES {
            let mut args = change_command(change);
            for arg in &mut args {
                if *arg == STORY {
                    *arg = id;
                }
            }
            let args = session.change_args(&args, "Probe-1");
            let before = session.snapshot();
            let run = session.run(&args);
            assert_eq!(run.exit, Some(4), "{change} {id:?}: {}", run.stderr);
            assert!(
                run.stderr.starts_with("4"),
                "{change} {id:?}: {}",
                run.stderr
            );
            assert!(
                !run.stderr.contains("/home/"),
                "path leaked: {}",
                run.stderr
            );
            assert_eq!(session.snapshot(), before, "{change} {id:?} changed a file");
        }
    }
}
