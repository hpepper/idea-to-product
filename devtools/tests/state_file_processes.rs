//! Tester cases for Task-3: the state file of WFST-STORY-00001 across real processes.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`:
//! WFST-AR-00010, WFST-AR-00012, WFST-AR-00017, WFST-AR-00019, WFST-AR-00021 to WFST-AR-00023,
//! WFST-AR-00026 to WFST-AR-00028, WFST-AR-00039, WFST-AR-00041 to WFST-AR-00043,
//! WFST-AR-00046, WFST-AR-00048, WFST-AR-00088 to WFST-AR-00090, WFST-AR-00095,
//! WFST-AR-00096, WFST-FR-00009, WFST-FR-00077, WFST-FR-00078, and WFST-FR-00200,
//! with WFST-STORY-00001-Criterion-1 to Criterion-4, Criterion-6, and Criterion-7
//! in `devtools/docs/USER_STORIES.md`.
//! Each process of the `planstatemachine` binary is a restart:
//! the binary keeps no state between runs other than the state file.
//! Each test name starts with the requirement ID it verifies.
//! All data is synthetic.

mod cli_support;

use std::fs;
use std::process::{Command, Output, Stdio};
use std::thread;
use std::time::Duration;

use cli_support::App;

fn binary(app: &App, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_planstatemachine"))
        .args(args)
        .args(["--app", &app.app_arg()])
        .output()
        .unwrap()
}

/// Runs a command in a new process of the binary; the command must be accepted.
fn accepted(app: &App, args: &[&str]) -> String {
    let output = binary(app, args);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "{args:?}: {stderr}");
    String::from_utf8(output.stdout).unwrap()
}

/// Runs a state-changing command as the planner in a new process.
fn change(app: &App, request: &str, args: &[&str]) -> String {
    let mut all = args.to_vec();
    all.extend(["--by", "planner", "--request", request]);
    accepted(app, &all)
}

/// The value of the first field named `key` on the line of the state file that starts with `prefix`.
fn field<'a>(state: &'a str, prefix: &str, key: &str) -> &'a str {
    let line = state
        .lines()
        .find(|line| line.starts_with(prefix))
        .unwrap_or_else(|| panic!("no line starts with {prefix:?}"));
    line.split('\t')
        .find_map(|part| part.strip_prefix(&format!("{key}=")))
        .unwrap_or_else(|| panic!("no field {key} on {line:?}"))
}

/// WFST-STORY-00001-Criterion-1, WFST-AR-00010, and WFST-FR-00009:
/// items, answers, and pending questions recorded by earlier processes are read back
/// unchanged by new processes, and the expected values come from the input, not from an
/// earlier read.
#[test]
fn wfst_ar_00010_wfst_fr_00009_items_answers_and_questions_survive_a_restart() {
    let app = App::new("processes_restart");
    let steps: [&[&str]; 15] = [
        &["req", "status", "--id", "Req-1", "--status", "draft"],
        &["req", "status", "--id", "Req-1", "--status", "approved"],
        &["req", "status", "--id", "Req-2", "--status", "draft"],
        &["req", "status", "--id", "Req-2", "--status", "approved"],
        &[
            "req",
            "status",
            "--id",
            "Req-2",
            "--status",
            "superseded",
            "--replaced-by",
            "Req-1",
        ],
        &["story", "add", "--id", "Story-1", "--increment", "Inc-1"],
        &[
            "story",
            "add",
            "--id",
            "Story-2",
            "--increment",
            "Inc-2",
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
            "--done-when",
            "Criterion-1",
            "--done-when",
            "Criterion-2",
            "--covers",
            "Req-1",
        ],
        &[
            "task",
            "add",
            "--id",
            "Task-2",
            "--story",
            "Story-2",
            "--kind",
            "defect",
            "--increment",
            "Inc-2",
            "--depends",
            "Task-1",
            "--done-when",
            "Criterion-1",
        ],
        &[
            "answer",
            "record",
            "--item",
            "plan",
            "--agent",
            "orchestrator",
            "--question",
            "Approve the plan?",
            "--answer",
            "Yes.\nSecond line.",
            "--approves-plan",
        ],
        &["task", "state", "--id", "Task-1", "--to", "in-progress"],
        &[
            "task",
            "state",
            "--id",
            "Task-1",
            "--to",
            "verified",
            "--changed-file",
            "src/a.rs",
            "--summary",
            "Adds a",
            "--finding",
            "Minor: rename",
        ],
        &[
            "task",
            "state",
            "--id",
            "Task-2",
            "--to",
            "waiting",
            "--reason",
            "Waits for the product owner",
        ],
        &[
            "question",
            "add",
            "--id",
            "Q-1",
            "--item",
            "Task-2",
            "--text",
            "Which one?",
            "--option",
            "first",
            "--option",
            "second",
            "--default",
            "first",
        ],
        &[
            "finding",
            "record",
            "--agent",
            "tester",
            "--item",
            "Task-1",
            "--location",
            "src/a.rs, fn a",
            "--text",
            "Token in the log",
        ],
    ];
    for (index, step) in steps.iter().enumerate() {
        change(&app, &format!("Restart-{index}"), step);
    }
    let saved = fs::read(app.state()).unwrap();

    assert_eq!(
        accepted(&app, &["task", "show", "--id", "Task-1"]),
        "Task: Task-1\nStory: Story-1\nKind: story\nIncrement: Inc-1\nState: verified\n\
         Done when: Criterion-1\nDone when: Criterion-2\nCovers: Req-1\n\
         Changed file: src/a.rs\tsummary: Adds a\nOpen review finding: Minor: rename\n"
    );
    assert_eq!(
        accepted(&app, &["task", "show", "--id", "Task-2"]),
        "Task: Task-2\nStory: Story-2\nKind: defect\nIncrement: Inc-2\nState: waiting\n\
         Wait reason: Waits for the product owner\nDepends on: Task-1\nDone when: Criterion-1\n"
    );
    let story = accepted(&app, &["story", "show", "--id", "Story-2"]);
    assert!(story.starts_with("Story: Story-2\n"), "{story}");
    assert!(story.contains("\nIncrement: Inc-2\n"), "{story}");
    assert!(story.contains("\nDepends on: Story-1\n"), "{story}");
    let answers = accepted(&app, &["answer", "find", "--item", "plan"]);
    assert!(answers.starts_with("Answer: "), "{answers}");
    assert!(
        answers.ends_with(
            "\tagent: orchestrator\tapproves-plan: yes\tquestion: Approve the plan?\t\
             text: Yes.\\nSecond line.\n"
        ),
        "{answers}"
    );
    assert_eq!(
        accepted(&app, &["question", "list"]),
        "Question: Q-1\titem: Task-2\ttext: Which one?\toption: first\toption: second\t\
         default: first\n"
    );
    let findings = accepted(&app, &["finding", "list"]);
    assert!(
        findings.starts_with(
            "Finding: Finding-1\tstatus: open\titem: Task-1\tlocation: src/a.rs, fn a\t\
             agent: tester\t"
        ),
        "{findings}"
    );
    assert!(
        findings.ends_with("\ttext: Token in the log\n"),
        "{findings}"
    );
    let state = String::from_utf8(saved.clone()).unwrap();
    assert_eq!(
        field(&state, "requirement\tid=Req-2", "status"),
        "superseded"
    );
    assert_eq!(
        field(&state, "requirement\tid=Req-2", "replaced-by"),
        "Req-1"
    );
    assert_eq!(
        accepted(&app, &["revision"]),
        format!("Revision: {}\n", steps.len())
    );

    // Reading in new processes changes nothing, and the state lives only in the state file.
    assert_eq!(fs::read(app.state()).unwrap(), saved);
    assert_eq!(
        app.tree(),
        vec![
            "app",
            "app/docs",
            "app/docs/PLAN_STATE.txt",
            "app/docs/PLAN_STATUS.md"
        ]
    );
}

/// WFST-STORY-00001-Criterion-2 and WFST-AR-00012:
/// a process killed at any point of a change leaves the complete state before the change
/// or the complete state after it, and the next process accepts the file.
#[test]
fn wfst_ar_00012_killed_process_leaves_complete_old_or_new_state() {
    let app = App::new("processes_killed");
    let twin = App::new("processes_killed_twin");
    change(
        &app,
        "Seed",
        &["story", "add", "--id", "Story-0", "--increment", "Inc-1"],
    );
    let (mut old_seen, mut new_seen) = (0, 0);
    for round in 0..40u64 {
        let before = fs::read(app.state()).unwrap();
        // The twin runs the same command to completion on a copy of the state file,
        // which gives the exact complete state after the command.
        fs::write(twin.state(), &before).unwrap();
        let story = format!("Story-{}", round + 1);
        let request = format!("Kill-{round}");
        let args = [
            "story",
            "add",
            "--id",
            story.as_str(),
            "--increment",
            "Inc-1",
            "--by",
            "planner",
            "--request",
            request.as_str(),
        ];
        accepted(&twin, &args);
        let after = fs::read(twin.state()).unwrap();

        let mut child = Command::new(env!("CARGO_BIN_EXE_planstatemachine"))
            .args(args)
            .args(["--app", &app.app_arg()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        thread::sleep(Duration::from_micros(round * 100));
        let _ = child.kill();
        child.wait().unwrap();

        let now = fs::read(app.state()).unwrap();
        if now == before {
            old_seen += 1;
        } else {
            assert_eq!(now, after, "round {round}: a partial state file was left");
            new_seen += 1;
        }
        // WFST-AR-00027: the next change runs without waiting for the killed process,
        // whatever the stale temporary files hold.
        let probe = format!("Probe-{round}");
        let next = bounded(
            &app,
            &[
                "story",
                "add",
                "--id",
                &format!("Probe-{round}"),
                "--increment",
                "Inc-9",
                "--by",
                "planner",
                "--request",
                probe.as_str(),
            ],
        );
        assert_eq!(
            next.status.code(),
            Some(0),
            "round {round}: {}",
            String::from_utf8_lossy(&next.stderr)
        );
    }
    assert_eq!(old_seen + new_seen, 40);
}

/// Runs a command in a new process and fails the test when the process does not end
/// within 10 seconds, so that a command that waits for a lock cannot hang the suite.
fn bounded(app: &App, args: &[&str]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_planstatemachine"))
        .args(args)
        .args(["--app", &app.app_arg()])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    for _ in 0..1000 {
        if child.try_wait().unwrap().is_some() {
            return child.wait_with_output().unwrap();
        }
        thread::sleep(Duration::from_millis(10));
    }
    let _ = child.kill();
    let _ = child.wait();
    panic!("{args:?} waited more than 10 seconds");
}

/// WFST-AR-00026: changes sent by separate processes at the same time all apply,
/// one after the other, and none is lost.
#[test]
fn wfst_ar_00026_concurrent_processes_lose_no_change() {
    let app = App::new("processes_concurrent");
    let processes = 8;
    let children: Vec<_> = (1..=processes)
        .map(|number| {
            Command::new(env!("CARGO_BIN_EXE_planstatemachine"))
                .args([
                    "story",
                    "add",
                    "--id",
                    &format!("Story-{number}"),
                    "--increment",
                    "Inc-1",
                    "--by",
                    "planner",
                    "--request",
                    &format!("Parallel-{number}"),
                    "--app",
                    &app.app_arg(),
                ])
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap()
        })
        .collect();
    for child in children {
        let output = child.wait_with_output().unwrap();
        assert_eq!(
            output.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    let state = app.state_text();
    for number in 1..=processes {
        assert_eq!(
            state
                .lines()
                .filter(|line| line.starts_with(&format!("story\tid=Story-{number}\t")))
                .count(),
            1,
            "Story-{number}"
        );
    }
    assert_eq!(
        accepted(&app, &["revision"]),
        format!("Revision: {processes}\n")
    );
    app.assert_report_current();
}

/// The IDs of the story, task, requirement, question, and finding records,
/// in the order of the state file.
fn ids(state: &str) -> Vec<String> {
    state
        .lines()
        .filter(|line| !line.starts_with("request\t") && !line.starts_with("answer\t"))
        .filter_map(|line| line.split('\t').find_map(|part| part.strip_prefix("id=")))
        .map(str::to_owned)
        .collect()
}

/// WFST-STORY-00001-Criterion-7, WFST-AR-00028, WFST-FR-00077, WFST-FR-00078, and
/// WFST-FR-00200: IDs keep their value and order through later changes,
/// and the ID of a retired, superseded, answered, or closed item is never used again.
#[test]
fn wfst_fr_00077_wfst_fr_00078_wfst_fr_00200_ids_are_never_renumbered_or_reused() {
    let app = App::new("ids_stable");
    for step in [
        &["req", "status", "--id", "Req-5", "--status", "draft"][..],
        &["req", "status", "--id", "Req-5", "--status", "approved"],
        &["req", "status", "--id", "Req-2", "--status", "draft"],
        &["req", "status", "--id", "Req-2", "--status", "approved"],
        &["story", "add", "--id", "Story-9", "--increment", "Inc-1"],
        &["story", "add", "--id", "Story-1", "--increment", "Inc-1"],
        &[
            "task",
            "add",
            "--id",
            "Task-7",
            "--story",
            "Story-9",
            "--kind",
            "story",
            "--increment",
            "Inc-1",
            "--done-when",
            "Criterion-1",
        ],
        &[
            "task",
            "add",
            "--id",
            "Task-2",
            "--story",
            "Story-1",
            "--kind",
            "story",
            "--increment",
            "Inc-1",
            "--done-when",
            "Criterion-1",
        ],
        &[
            "question",
            "add",
            "--id",
            "Q-4",
            "--item",
            "Task-2",
            "--text",
            "Go?",
            "--option",
            "yes",
            "--default",
            "yes",
        ],
        &[
            "finding",
            "record",
            "--agent",
            "tester",
            "--item",
            "Task-2",
            "--location",
            "src/a.rs, fn a",
            "--text",
            "First",
        ],
        &[
            "finding",
            "record",
            "--agent",
            "tester",
            "--item",
            "Task-2",
            "--location",
            "src/a.rs, fn b",
            "--text",
            "Second",
        ],
    ] {
        app.change(step);
    }
    let first_ids = ids(&app.state_text());
    assert_eq!(
        first_ids,
        [
            "Inc-1",
            "Req-5",
            "Req-2",
            "Story-9",
            "Story-1",
            "Task-7",
            "Task-2",
            "Q-4",
            "Finding-1",
            "Finding-2"
        ]
    );

    for step in [
        &["task", "state", "--id", "Task-7", "--to", "retired"][..],
        &["story", "retire", "--id", "Story-9"],
        &[
            "req",
            "status",
            "--id",
            "Req-2",
            "--status",
            "superseded",
            "--replaced-by",
            "Req-5",
        ],
        &[
            "answer",
            "record",
            "--item",
            "Task-2",
            "--agent",
            "orchestrator",
            "--question",
            "Go?",
            "--answer",
            "Yes.",
            "--question-id",
            "Q-4",
        ],
        &["finding", "close", "--id", "Finding-2", "--reason", "Fixed"],
    ] {
        app.change(step);
    }
    // The pending question became an answer; every other ID stays as it was, in place.
    let kept: Vec<String> = first_ids.into_iter().filter(|id| id != "Q-4").collect();
    assert_eq!(ids(&app.state_text()), kept);

    let reuses: [(&[&str], &str); 7] = [
        (
            &["story", "add", "--id", "Story-9", "--increment", "Inc-1"],
            "Story-9",
        ),
        (
            &[
                "task",
                "add",
                "--id",
                "Task-7",
                "--story",
                "Story-1",
                "--kind",
                "story",
                "--increment",
                "Inc-1",
                "--done-when",
                "Criterion-1",
            ],
            "Task-7",
        ),
        (
            &["story", "add", "--id", "Req-2", "--increment", "Inc-1"],
            "Req-2",
        ),
        (
            &[
                "task",
                "add",
                "--id",
                "Story-9",
                "--story",
                "Story-1",
                "--kind",
                "story",
                "--increment",
                "Inc-1",
                "--done-when",
                "Criterion-1",
            ],
            "Story-9",
        ),
        (
            &["req", "status", "--id", "Task-7", "--status", "draft"],
            "Task-7",
        ),
        (
            &[
                "question",
                "add",
                "--id",
                "Q-4",
                "--item",
                "Task-2",
                "--text",
                "Again?",
                "--option",
                "yes",
                "--default",
                "yes",
            ],
            "Q-4",
        ),
        (
            &["story", "add", "--id", "Story-1", "--increment", "Inc-2"],
            "Story-1",
        ),
    ];
    for (index, (command, id)) in reuses.iter().enumerate() {
        let request = format!("Reuse-{index}");
        let mut args = command.to_vec();
        args.extend(["--request", request.as_str()]);
        let outcome = app.refused(&args, 409);
        assert!(
            outcome.stderr.contains(id),
            "{command:?}: {}",
            outcome.stderr
        );
    }

    // A new finding takes the next number; the closed Finding-2 is not used again.
    let recorded = app.change(&[
        "finding",
        "record",
        "--agent",
        "tester",
        "--item",
        "Task-2",
        "--location",
        "src/a.rs, fn c",
        "--text",
        "Third",
    ]);
    assert!(recorded.starts_with("Finding: Finding-3\t"), "{recorded}");
}

/// WFST-AR-00021 and WFST-AR-00089, security: a hand-edited identifier that names a path
/// outside the application is refused, and no command writes outside the application.
#[test]
fn wfst_ar_00021_wfst_ar_00089_path_traversal_identifier_in_state_file_is_refused() {
    let app = App::new("ids_traversal");
    cli_support::approved_plan(&app);
    let valid = app.state_text();
    for hostile in ["../../outside", "/etc/passwd", "..", "Story-1/../x"] {
        let broken = valid.replacen("story\tid=Story-1\t", &format!("story\tid={hostile}\t"), 1);
        assert_ne!(broken, valid);
        fs::write(app.state(), &broken).unwrap();
        let before = app.tree();
        for args in [
            &["next"][..],
            &["story", "defer", "--id", "Story-1", "--request", "Probe-1"],
        ] {
            let outcome = app.refused(args, 422);
            assert!(
                outcome.stderr.contains("line 4:"),
                "{hostile}: {}",
                outcome.stderr
            );
        }
        assert_eq!(app.tree(), before, "{hostile}");
    }
}

/// Every read-only command, with the flags it needs.
const READ_ONLY_COMMANDS: [&[&str]; 9] = [
    &["next"],
    &["revision"],
    &["report"],
    &["task", "show", "--id", "Task-1"],
    &["story", "show", "--id", "Story-1"],
    &["answer", "find", "--item", "plan"],
    &["question", "list"],
    &[
        "finding",
        "find",
        "--location",
        "src/a.rs, fn a",
        "--text",
        "Token",
    ],
    &["finding", "list"],
];

/// Every state-changing command, well formed, without `--request`, `--by`, and `--app`.
/// `IMPORT` stands for the path of an import file.
const CHANGE_COMMANDS: [&[&str]; 16] = [
    &["story", "add", "--id", "Story-9", "--increment", "Inc-1"],
    &["story", "defer", "--id", "Story-1"],
    &["story", "retire", "--id", "Story-1"],
    &[
        "story",
        "bring-back",
        "--id",
        "Story-1",
        "--increment",
        "Inc-1",
    ],
    &["story", "reopen", "--id", "Story-1"],
    &[
        "task",
        "add",
        "--id",
        "Task-9",
        "--story",
        "Story-1",
        "--kind",
        "story",
        "--increment",
        "Inc-1",
    ],
    &["task", "update", "--id", "Task-1", "--clear-depends"],
    &["task", "state", "--id", "Task-1", "--to", "in-progress"],
    &[
        "acceptance",
        "record",
        "--story",
        "Story-1",
        "--result",
        "passed",
    ],
    &[
        "question",
        "add",
        "--id",
        "Q-9",
        "--item",
        "Task-1",
        "--text",
        "Go?",
        "--option",
        "yes",
        "--default",
        "yes",
    ],
    &[
        "answer",
        "record",
        "--item",
        "Task-1",
        "--agent",
        "orchestrator",
        "--question",
        "Go?",
        "--answer",
        "Yes.",
    ],
    &["req", "status", "--id", "Req-9", "--status", "draft"],
    &[
        "finding",
        "record",
        "--agent",
        "tester",
        "--item",
        "Task-1",
        "--location",
        "src/b.rs, fn b",
        "--text",
        "Probe",
    ],
    &["finding", "close", "--id", "Finding-1", "--reason", "Fixed"],
    &[
        "finding",
        "reopen",
        "--id",
        "Finding-1",
        "--reason",
        "Again",
    ],
    &["import", "--file", "IMPORT"],
];

/// Every command of the tool, each as the full argument list of one process
/// without `--app`; each change gets its own request ID.
fn every_command(import: &str) -> Vec<Vec<String>> {
    let read = READ_ONLY_COMMANDS
        .iter()
        .map(|command| command.iter().map(|word| word.to_string()).collect());
    let change = CHANGE_COMMANDS.iter().enumerate().map(|(index, command)| {
        let mut args: Vec<String> = command
            .iter()
            .map(|word| if *word == "IMPORT" { import } else { word })
            .map(str::to_owned)
            .collect();
        args.extend(["--by", "planner", "--request"].map(str::to_owned));
        args.push(format!("Every-{index}"));
        args
    });
    read.chain(change).collect()
}

fn run_in(app_dir: &str, args: &[String]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_planstatemachine"))
        .args(args)
        .args(["--app", app_dir])
        .output()
        .unwrap()
}

/// Checks a refusal of a process: exit status 4, nothing on standard output, and a first
/// line of standard error that starts with the status code and holds a reason.
fn assert_refused_process(output: &Output, status: &str, context: impl std::fmt::Debug) -> String {
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert_eq!(output.status.code(), Some(4), "{context:?}: {stderr}");
    assert!(output.stdout.is_empty(), "{context:?}");
    let first = stderr.lines().next().unwrap_or_default();
    assert!(first.starts_with(status), "{context:?}: {stderr}");
    assert!(
        first.len() > status.len() + 2,
        "{context:?}: no reason: {stderr}"
    );
    stderr
}

/// A valid state file of the plan that `story add` of Story-1 in Inc-1 writes,
/// used as an import file.
fn import_file(app: &App) -> String {
    let path = app.root.join("import.txt");
    fs::write(
        &path,
        "planstatemachine-state 1\nincrement\tid=Inc-1\n\
         story\tid=Story-1\tincrement=Inc-1\tdepends=\tplacement=active\tacceptance=pending\t\
         failed=0\trecheck=\twaivers=\ttest-files=\n",
    )
    .unwrap();
    path.display().to_string()
}

/// WFST-AR-00042 and WFST-AR-00043: without a `docs` directory, every command of a new
/// process is refused with a message that names the missing path, and nothing is created.
#[test]
fn wfst_ar_00042_wfst_ar_00043_missing_docs_refuses_every_command_and_creates_nothing() {
    let app = App::bare("processes_no_docs");
    let import = import_file(&app);
    fs::create_dir_all(app.path()).unwrap();
    let missing_app = app.root.join("no_app").display().to_string();
    for (app_dir, missing) in [
        (app.app_arg(), app.docs().display().to_string()),
        (missing_app.clone(), format!("{missing_app}/docs")),
    ] {
        for args in every_command(&import) {
            let output = run_in(&app_dir, &args);
            let stderr = assert_refused_process(&output, "404 ", &args);
            assert!(stderr.contains(&missing), "{args:?}: {stderr}");
        }
    }
    assert_eq!(app.tree(), vec!["app", "import.txt"]);
}

/// WFST-AR-00039, WFST-AR-00046, WFST-AR-00089, and WFST-AR-00090, security:
/// a `docs` directory, state file, or status report that is a symbolic link refuses every
/// command, before the tool reads the linked state file, and nothing outside changes.
#[test]
fn wfst_ar_00039_wfst_ar_00046_linked_docs_state_or_report_refuses_every_command() {
    for (case, link) in ["docs", "state", "report"].into_iter().enumerate() {
        let app = App::new(&format!("processes_link_{case}"));
        let import = import_file(&app);
        cli_support::approved_plan(&app);
        let outside = app.root.join("outside");
        fs::create_dir_all(&outside).unwrap();
        // The linked target is a broken state file, so a refusal for its content would
        // show that the tool read through the link first, WFST-AR-00046.
        let target = match link {
            "docs" => {
                fs::copy(app.report(), outside.join("PLAN_STATUS.md")).unwrap();
                fs::write(outside.join("PLAN_STATE.txt"), "broken\n").unwrap();
                fs::remove_dir_all(app.docs()).unwrap();
                std::os::unix::fs::symlink(&outside, app.docs()).unwrap();
                outside.clone()
            }
            "state" => {
                let target = outside.join("PLAN_STATE.txt");
                fs::write(&target, "broken\n").unwrap();
                fs::remove_file(app.state()).unwrap();
                std::os::unix::fs::symlink(&target, app.state()).unwrap();
                target
            }
            _ => {
                let target = outside.join("PLAN_STATUS.md");
                fs::write(&target, "outside\n").unwrap();
                fs::remove_file(app.report()).unwrap();
                std::os::unix::fs::symlink(&target, app.report()).unwrap();
                target
            }
        };
        let tree = app.tree();
        let outside_files: Vec<Vec<u8>> = cli_support::tree(&outside)
            .iter()
            .map(|name| fs::read(outside.join(name)).unwrap())
            .collect();
        for args in every_command(&import) {
            let output = run_in(&app.app_arg(), &args);
            let stderr = assert_refused_process(&output, "403 ", (link, &args));
            assert!(!stderr.contains("line "), "{link}, {args:?}: {stderr}");
        }
        assert_eq!(app.tree(), tree, "{link}");
        let after: Vec<Vec<u8>> = cli_support::tree(&outside)
            .iter()
            .map(|name| fs::read(outside.join(name)).unwrap())
            .collect();
        assert_eq!(after, outside_files, "{link}");
        assert!(fs::symlink_metadata(&target).is_ok());
    }
}

/// WFST-AR-00017, WFST-AR-00018, and WFST-STORY-00001-Criterion-3 and Criterion-4:
/// on an empty plan, a refused change creates no file, and the first accepted change
/// creates the state file and the status report.
#[test]
fn wfst_ar_00017_first_accepted_change_creates_the_state_file_and_a_refused_one_does_not() {
    let app = App::new("processes_first_change");
    for refused in [
        &["task", "state", "--id", "Task-1", "--to", "done"][..],
        &["story", "add", "--id", "Story 1", "--increment", "Inc-1"],
        &["finding", "close", "--id", "Finding-1", "--reason", "Fixed"],
    ] {
        let mut args = refused.to_vec();
        args.extend(["--by", "planner", "--request", "Refused-1"]);
        let output = binary(&app, &args);
        assert_eq!(output.status.code(), Some(4), "{refused:?}");
        assert_eq!(app.tree(), vec!["app", "app/docs"], "{refused:?}");
    }
    change(
        &app,
        "First-1",
        &["story", "add", "--id", "Story-1", "--increment", "Inc-1"],
    );
    assert_eq!(
        app.tree(),
        vec![
            "app",
            "app/docs",
            "app/docs/PLAN_STATE.txt",
            "app/docs/PLAN_STATUS.md"
        ]
    );
    let state = app.state_text();
    assert!(
        state.contains("\nstory\tid=Story-1\tincrement=Inc-1\t"),
        "{state}"
    );
    app.assert_report_current();
}

/// WFST-AR-00095: a state file of exactly 10,485,760 bytes is read, and one byte more is
/// refused by every command before the tool reads it, naming the file and the limit.
#[test]
fn wfst_ar_00095_state_file_size_limit_boundary() {
    const LIMIT: usize = 10_485_760;
    let app = App::new("processes_size_limit");
    let import = import_file(&app);
    // A valid header, then one record padded to the limit, which the format refuses at
    // line 2; a refusal for line 2 shows that the tool read the file.
    let mut text = String::from("planstatemachine-state 1\nincrement\tid=");
    text.push_str(&"a".repeat(LIMIT - text.len() - 1));
    text.push('\n');
    assert_eq!(text.len(), LIMIT);
    fs::write(app.state(), &text).unwrap();
    for args in [&["next"][..], &["revision"]] {
        let output = binary(&app, args);
        let stderr = assert_refused_process(&output, "422 ", args);
        assert!(stderr.contains("line 2"), "{stderr}");
        assert!(!stderr.contains("10485760"), "{stderr}");
    }
    // One byte more: the extra byte breaks the final line feed rule as well, so only a
    // check made before reading gives the size message.
    text.push('x');
    fs::write(app.state(), &text).unwrap();
    for args in every_command(&import) {
        let output = run_in(&app.app_arg(), &args);
        let stderr = assert_refused_process(&output, "422 ", &args);
        assert!(stderr.contains("10485760"), "{args:?}: {stderr}");
        assert!(
            stderr.contains(&app.state().display().to_string()),
            "{args:?}: {stderr}"
        );
        assert!(!stderr.contains("line "), "{args:?}: {stderr}");
    }
    assert_eq!(fs::read(app.state()).unwrap(), text.as_bytes());
}

/// The fixture of the hand-edit cases, built by separate processes.
/// Lines: 1 header, 2 increment, 3 Req-1, 4 Req-2, 5 Story-1, 6 Task-1, 7 Task-2,
/// 8 question Q-1, 9 answer, 10 Finding-1, then the request records.
fn hand_edit_fixture(app: &App) {
    let steps: [&[&str]; 10] = [
        &["req", "status", "--id", "Req-1", "--status", "draft"],
        &["req", "status", "--id", "Req-1", "--status", "approved"],
        &["req", "status", "--id", "Req-2", "--status", "draft"],
        &["req", "status", "--id", "Req-2", "--status", "approved"],
        &["story", "add", "--id", "Story-1", "--increment", "Inc-1"],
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
            "--done-when",
            "Criterion-1",
            "--covers",
            "Req-1",
        ],
        &[
            "task",
            "add",
            "--id",
            "Task-2",
            "--story",
            "Story-1",
            "--kind",
            "story",
            "--increment",
            "Inc-1",
            "--depends",
            "Task-1",
            "--done-when",
            "Criterion-1",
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
            "Yes.",
            "--approves-plan",
        ],
        &[
            "question",
            "add",
            "--id",
            "Q-1",
            "--item",
            "Task-2",
            "--text",
            "Go?",
            "--option",
            "yes",
            "--default",
            "yes",
        ],
        &[
            "finding",
            "record",
            "--agent",
            "tester",
            "--item",
            "Task-1",
            "--location",
            "src/a.rs, fn a",
            "--text",
            "Token",
        ],
    ];
    for (index, step) in steps.iter().enumerate() {
        change(app, &format!("Fixture-{index}"), step);
    }
}

/// The state text with line `number`, counted from 1, passed through `edit`.
fn edit_line(state: &str, number: usize, edit: impl Fn(&str) -> String) -> String {
    state
        .lines()
        .enumerate()
        .map(|(index, line)| {
            if index + 1 == number {
                format!("{}\n", edit(line))
            } else {
                format!("{line}\n")
            }
        })
        .collect()
}

/// The line with `from` replaced once by `to`; the edit must change the line.
fn swap_text(from: &'static str, to: &'static str) -> impl Fn(&str) -> String {
    move |line| {
        assert!(line.contains(from), "{from:?} not in {line:?}");
        line.replacen(from, to, 1)
    }
}

/// WFST-STORY-00001-Criterion-3 and Criterion-6, with WFST-AR-00019, WFST-AR-00022,
/// WFST-AR-00023, WFST-AR-00041, WFST-AR-00048, WFST-AR-00088, and WFST-AR-00096:
/// each kind of hand edit that a rule names is refused by a reading process and by a
/// changing process, with the line number and a reason, and the state file, the report,
/// and the `docs` directory stay unchanged.
#[test]
fn wfst_ar_00019_wfst_ar_00022_wfst_ar_00041_wfst_ar_00088_each_hand_edit_is_refused_by_processes()
{
    let app = App::new("processes_hand_edits");
    hand_edit_fixture(&app);
    let valid = app.state_text();
    let lines: Vec<&str> = valid.lines().collect();
    assert!(lines[1].starts_with("increment\tid=Inc-1"));
    assert!(lines[3].starts_with("requirement\tid=Req-2\t"));
    assert!(lines[4].starts_with("story\tid=Story-1\t"));
    assert!(lines[5].starts_with("task\tid=Task-1\t"));
    assert!(lines[6].starts_with("task\tid=Task-2\t"));
    assert!(lines[7].starts_with("question\tid=Q-1\t"));
    assert!(lines[8].starts_with("answer\t"));
    assert!(lines[9].starts_with("finding\tid=Finding-1\t"));
    let with_line = |at: usize, line: &str| {
        let mut all: Vec<&str> = lines.clone();
        all.insert(at, line);
        all.iter()
            .map(|line| format!("{line}\n"))
            .collect::<String>()
    };
    let swapped = |first: usize, second: usize| {
        let mut all: Vec<&str> = lines.clone();
        all.swap(first - 1, second - 1);
        all.iter()
            .map(|line| format!("{line}\n"))
            .collect::<String>()
    };
    // Each case: the rule and clause, the edited file, and the line the refusal names.
    let cases: Vec<(&str, String, usize)> = vec![
        (
            "WFST-AR-00019 unknown format version",
            edit_line(&valid, 1, |_| "planstatemachine-state 2".to_owned()),
            1,
        ),
        (
            "WFST-AR-00019 unknown field",
            edit_line(&valid, 2, |line| format!("{line}\textra=1")),
            2,
        ),
        (
            "WFST-AR-00019 record without a required field",
            edit_line(&valid, 3, swap_text("\treplaced-by=", "")),
            3,
        ),
        (
            "WFST-AR-00019 record out of the type order",
            swapped(8, 9),
            9,
        ),
        (
            "WFST-AR-00019 field without =",
            edit_line(&valid, 2, swap_text("id=Inc-1", "idInc-1")),
            2,
        ),
        (
            "WFST-AR-00019 field given twice",
            edit_line(&valid, 2, |line| format!("{line}\tid=Inc-1")),
            2,
        ),
        (
            "WFST-AR-00019 unknown escape sequence",
            edit_line(&valid, 8, swap_text("text=Go?", "text=Go\\q")),
            8,
        ),
        (
            "WFST-AR-00019 changed files and summaries differ in length",
            edit_line(
                &valid,
                6,
                swap_text("changed-files=\t", "changed-files=src/a.rs\t"),
            ),
            6,
        ),
        (
            "WFST-AR-00022 story dependency on a missing story",
            edit_line(&valid, 5, swap_text("depends=\t", "depends=Story-9\t")),
            5,
        ),
        (
            "WFST-AR-00022 task of a missing story",
            edit_line(&valid, 6, swap_text("story=Story-1", "story=Story-9")),
            6,
        ),
        (
            "WFST-AR-00022 ID used twice",
            edit_line(&valid, 7, swap_text("id=Task-2", "id=Task-1")),
            7,
        ),
        (
            "WFST-AR-00022 wait reason of a task that is not waiting",
            edit_line(&valid, 6, swap_text("wait=\t", "wait=Later\t")),
            6,
        ),
        (
            "WFST-AR-00022 waiting task without a wait reason",
            edit_line(&valid, 6, swap_text("state=planned", "state=waiting")),
            6,
        ),
        (
            "WFST-AR-00022 replacement of a requirement that is not superseded",
            edit_line(&valid, 4, swap_text("replaced-by=", "replaced-by=Req-1")),
            4,
        ),
        (
            "WFST-AR-00022 superseded requirement without a replacement",
            edit_line(&valid, 4, swap_text("status=approved", "status=superseded")),
            4,
        ),
        (
            "WFST-AR-00041 increment in two records",
            with_line(2, "increment\tid=Inc-1"),
            3,
        ),
        (
            "WFST-AR-00041 story naming an increment without a record",
            edit_line(&valid, 5, swap_text("increment=Inc-1", "increment=Inc-9")),
            5,
        ),
        (
            "WFST-AR-00041 active story without an increment",
            edit_line(&valid, 5, swap_text("increment=Inc-1", "increment=")),
            5,
        ),
        (
            "WFST-AR-00041 deferred story with an increment",
            edit_line(
                &valid,
                5,
                swap_text("placement=active", "placement=deferred"),
            ),
            5,
        ),
        (
            "WFST-AR-00041 story dependency on itself",
            edit_line(&valid, 5, swap_text("depends=\t", "depends=Story-1\t")),
            5,
        ),
        (
            "WFST-AR-00041 dependency on a retired task",
            edit_line(&valid, 6, swap_text("state=planned", "state=retired")),
            7,
        ),
        (
            "WFST-AR-00041 same ID twice in a covered list",
            edit_line(&valid, 6, swap_text("covers=Req-1", "covers=Req-1,Req-1")),
            6,
        ),
        (
            "WFST-AR-00041 covered ID that is not a requirement",
            edit_line(&valid, 6, swap_text("covers=Req-1", "covers=Story-1")),
            6,
        ),
        (
            "WFST-AR-00041 replacement equal to its own requirement",
            edit_line(&valid, 4, |line| {
                line.replacen("status=approved", "status=superseded", 1)
                    .replacen("replaced-by=", "replaced-by=Req-2", 1)
            }),
            4,
        ),
        (
            "WFST-AR-00041 requirement with the ID plan",
            edit_line(&valid, 4, swap_text("id=Req-2", "id=plan")),
            4,
        ),
        (
            "WFST-AR-00041 question ID of a pending question and an answer",
            edit_line(&valid, 9, swap_text("question-id=", "question-id=Q-1")),
            9,
        ),
        (
            "WFST-AR-00041 approval marker on an answer not about the plan",
            edit_line(&valid, 9, swap_text("item=plan", "item=Task-1")),
            9,
        ),
        (
            "WFST-AR-00048 cycle of task dependencies",
            edit_line(&valid, 6, swap_text("depends=\t", "depends=Task-2\t")),
            6,
        ),
        (
            "WFST-AR-00088 finding ID with a leading zero",
            edit_line(&valid, 10, swap_text("id=Finding-1", "id=Finding-01")),
            10,
        ),
        (
            "WFST-AR-00088 finding number not its position",
            edit_line(&valid, 10, swap_text("id=Finding-1", "id=Finding-2")),
            10,
        ),
        (
            "WFST-AR-00088 finding item that is not a task or story",
            edit_line(&valid, 10, swap_text("item=Task-1", "item=Req-1")),
            10,
        ),
        (
            "WFST-AR-00088 closed finding without a close reason",
            edit_line(&valid, 10, swap_text("status=open", "status=closed")),
            10,
        ),
        (
            "WFST-AR-00088 open finding with a close reason",
            edit_line(&valid, 10, swap_text("reason=\t", "reason=Fixed\t")),
            10,
        ),
        (
            "WFST-AR-00088 closed finding with a reopen reason",
            edit_line(&valid, 10, |line| {
                line.replacen("status=open", "status=closed", 1)
                    .replacen("reason=\t", "reason=Fixed\t", 1)
                    .replacen("reopened=\t", "reopened=Again\t", 1)
            }),
            10,
        ),
        (
            "WFST-AR-00096 date not in the calendar",
            edit_line(&valid, 10, |line| {
                let date = line.split('\t').find(|f| f.starts_with("date=")).unwrap();
                line.replacen(date, "date=2026-02-29", 1)
            }),
            10,
        ),
    ];
    let docs = cli_support::tree(&app.docs());
    let report = fs::read(app.report()).unwrap();
    for (case, broken, line) in cases {
        assert_ne!(broken, valid, "{case}: the edit changed nothing");
        fs::write(app.state(), &broken).unwrap();
        for args in [
            &["next"][..],
            &["story", "add", "--id", "Story-8", "--increment", "Inc-1"],
        ] {
            let mut all = args.to_vec();
            if args.len() > 1 {
                all.extend(["--by", "planner", "--request", "Edit-1"]);
            }
            let output = binary(&app, &all);
            let stderr = assert_refused_process(&output, "422 ", (case, args));
            assert!(
                stderr.contains(&format!("line {line}:")),
                "{case}, {args:?}: {stderr}"
            );
        }
        assert_eq!(fs::read(app.state()).unwrap(), broken.as_bytes(), "{case}");
        assert_eq!(fs::read(app.report()).unwrap(), report, "{case}");
        assert_eq!(cli_support::tree(&app.docs()), docs, "{case}");
    }
    // The valid file is accepted again, so each refusal came from its edit alone.
    fs::write(app.state(), &valid).unwrap();
    accepted(&app, &["next"]);
}
