//! Story acceptance pass of WFST-STORY-00003, derived state, across Task-6 and Task-7.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`: WFST-AR-00055, WFST-AR-00093,
//! WFST-AR-00139, WFST-AR-00157, WFST-AR-00158, WFST-FR-00020, WFST-FR-00025 to WFST-FR-00029,
//! WFST-FR-00031 to WFST-FR-00034, WFST-FR-00045 to WFST-FR-00047,
//! WFST-FR-00050 to WFST-FR-00052, WFST-FR-00054 to WFST-FR-00057, WFST-FR-00073,
//! WFST-FR-00074, WFST-FR-00079 to WFST-FR-00096, and WFST-FR-00204,
//! for WFST-STORY-00003-Criterion-1 to Criterion-7 in `devtools/docs/USER_STORIES.md`,
//! and the re-check of WFST-AR-00159 with WFST-AR-00160 and WFST-AR-00161.
//! The cases cross both tasks: one plan walks through every story state while the
//! coverage lines of Task-6 follow the task states that Task-7 derives the story state from.
//! Every refusal is checked for its exact status code with the shared `App::refused`,
//! so a refusal for another reason fails the test.
//! All data is synthetic.

mod cli_support;

use std::fs;

use cli_support::{App, approved_plan};

fn field(output: &str, key: &str) -> Vec<String> {
    let prefix = format!("{key}: ");
    output
        .lines()
        .filter_map(|line| line.strip_prefix(&prefix))
        .map(ToOwned::to_owned)
        .collect()
}

fn story_state(app: &App, story: &str) -> String {
    field(&app.ok(&["story", "show", "--id", story]), "State").remove(0)
}

fn report(app: &App) -> String {
    fs::read_to_string(app.report()).unwrap()
}

/// The bullet lines of one report section.
fn section(app: &App, heading: &str) -> Vec<String> {
    let text = report(app);
    let start = format!("## {heading}\n");
    let body = text
        .split(&start)
        .nth(1)
        .unwrap_or_else(|| panic!("{text}"));
    body.split("\n## ")
        .next()
        .unwrap()
        .lines()
        .filter(|line| line.starts_with("- "))
        .map(ToOwned::to_owned)
        .collect()
}

fn line_of(app: &App, heading: &str, item: &str) -> String {
    let prefix = format!("- {item}: ");
    section(app, heading)
        .into_iter()
        .find(|line| line.starts_with(&prefix))
        .unwrap_or_else(|| panic!("no line for {item} in {heading}"))
}

fn to(app: &App, task: &str, state: &str) -> String {
    let mut args = vec!["task", "state", "--id", task, "--to", state];
    if state == "waiting" {
        args.extend(["--reason", "Waits for a synthetic vendor"]);
    }
    app.change(&args)
}

fn finish(app: &App, task: &str) -> String {
    to(app, task, "in-progress");
    to(app, task, "verified");
    to(app, task, "done")
}

fn accept(app: &App, story: &str, result: &str) -> String {
    app.change(&[
        "acceptance",
        "record",
        "--by",
        "orchestrator",
        "--story",
        story,
        "--result",
        result,
    ])
}

fn req(app: &App, id: &str, status: &str) {
    app.change(&[
        "req",
        "status",
        "--by",
        "architect",
        "--id",
        id,
        "--status",
        status,
    ]);
}

fn add_task(app: &App, task: &str, story: &str, increment: &str, covers: &[&str]) {
    let mut args = vec![
        "task",
        "add",
        "--id",
        task,
        "--story",
        story,
        "--kind",
        "story",
        "--increment",
        increment,
        "--done-when",
        "Criterion-1",
    ];
    for id in covers {
        args.extend(["--covers", id]);
    }
    app.change(&args);
}

/// Checks the derived story states, increment states, and coverage lines in one step.
fn expect(app: &App, step: &str, stories: &[(&str, &str)], increments: &[&str], coverage: &[&str]) {
    for (story, state) in stories {
        assert_eq!(&story_state(app, story), state, "{step}: {story}");
        assert!(
            line_of(app, "Stories", story).starts_with(&format!("- {story}: {state},")),
            "{step}: {}",
            report(app)
        );
    }
    assert_eq!(section(app, "Increments"), increments, "{step}");
    assert_eq!(section(app, "Requirement Coverage"), coverage, "{step}");
    app.assert_report_current();
}

/// Three requirements, three stories in two increments, and four tasks added out of plan order.
fn story_plan(test: &str) -> App {
    let app = App::new(test);
    approved_plan(&app);
    for id in ["Req-2", "Req-3"] {
        req(&app, id, "draft");
        req(&app, id, "approved");
    }
    app.change(&["story", "add", "--id", "Story-2", "--increment", "Inc-2"]);
    app.change(&["story", "add", "--id", "Story-3", "--increment", "Inc-1"]);
    add_task(&app, "Task-5", "Story-2", "Inc-2", &["Req-1", "Req-2"]);
    add_task(&app, "Task-2", "Story-1", "Inc-1", &["Req-2"]);
    add_task(&app, "Task-3", "Story-3", "Inc-1", &["Req-1"]);
    app
}

/// Criterion-1, Criterion-2, Criterion-3, Criterion-6, and Criterion-7 in one plan:
/// each step changes only task states or records an acceptance result,
/// and the story states, increment states, and coverage lines follow without other commands.
#[test]
fn wfst_story_00003_criterion_1_2_3_6_7_end_to_end_derived_state_follows_task_states() {
    let app = story_plan("s3_end_to_end");
    let all = |s1: &'static str, s2: &'static str, s3: &'static str| {
        [("Story-1", s1), ("Story-2", s2), ("Story-3", s3)]
    };
    let open = ["- Inc-1: not done", "- Inc-2: not done"];

    expect(
        &app,
        "initial",
        &all("planned", "planned", "planned"),
        &open,
        &[
            "- Req-1: not implemented, not verified, covering tasks Task-1 planned, Task-3 planned, Task-5 planned",
            "- Req-2: not implemented, not verified, covering tasks Task-2 planned, Task-5 planned",
            "- Req-3: not implemented, not verified, covering tasks none",
        ],
    );

    to(&app, "Task-1", "in-progress");
    expect(
        &app,
        "Task-1 in progress",
        &all("in-progress", "planned", "planned"),
        &open,
        &[
            "- Req-1: not implemented, not verified, covering tasks Task-1 in-progress, Task-3 planned, Task-5 planned",
            "- Req-2: not implemented, not verified, covering tasks Task-2 planned, Task-5 planned",
            "- Req-3: not implemented, not verified, covering tasks none",
        ],
    );

    to(&app, "Task-1", "verified");
    let done = to(&app, "Task-1", "done");
    assert!(!done.contains("Story acceptance"), "{done}");
    to(&app, "Task-2", "waiting");
    expect(
        &app,
        "Task-1 done, Task-2 waiting",
        &all("waiting", "planned", "planned"),
        &open,
        &[
            "- Req-1: not implemented, not verified, covering tasks Task-1 done, Task-3 planned, Task-5 planned",
            "- Req-2: not implemented, not verified, covering tasks Task-2 waiting, Task-5 planned",
            "- Req-3: not implemented, not verified, covering tasks none",
        ],
    );

    // Criterion-1: the change of the last task alone makes the story ready.
    to(&app, "Task-2", "planned");
    finish(&app, "Task-2");
    let ready = app.ok(&["next"]);
    assert_eq!(ready, "Story acceptance: Story-1\n");
    expect(
        &app,
        "Story-1 ready",
        &all("ready-for-acceptance", "planned", "planned"),
        &open,
        &[
            "- Req-1: not implemented, not verified, covering tasks Task-1 done, Task-3 planned, Task-5 planned",
            "- Req-2: not implemented, not verified, covering tasks Task-2 done, Task-5 planned",
            "- Req-3: not implemented, not verified, covering tasks none",
        ],
    );

    // Criterion-7: a passed pass moves the ready story to done; Criterion-3: Story-3 keeps
    // Inc-1 open.
    let passed = accept(&app, "Story-1", "passed");
    assert!(
        passed.starts_with("Story done: Story-1\nHand off"),
        "{passed}"
    );
    assert!(!passed.contains("Increment done"), "{passed}");
    finish(&app, "Task-3");
    assert_eq!(story_state(&app, "Story-3"), "ready-for-acceptance");
    let failed = accept(&app, "Story-3", "failed");
    assert!(!failed.contains("Story done"), "{failed}");
    assert_eq!(story_state(&app, "Story-3"), "ready-for-acceptance");
    let passed = accept(&app, "Story-3", "passed");
    assert!(
        passed.starts_with("Story done: Story-3\nIncrement done: Inc-1\n"),
        "{passed}"
    );
    expect(
        &app,
        "Inc-1 done",
        &all("done", "planned", "done"),
        &["- Inc-1: done", "- Inc-2: not done"],
        &[
            "- Req-1: not implemented, not verified, covering tasks Task-1 done, Task-3 done, Task-5 planned",
            "- Req-2: not implemented, not verified, covering tasks Task-2 done, Task-5 planned",
            "- Req-3: not implemented, not verified, covering tasks none",
        ],
    );

    // Retiring the only task of Story-2 leaves a story without counted tasks: ready,
    // Task-5 still listed with its state, but no longer counted.
    let retired = to(&app, "Task-5", "retired");
    assert!(
        retired.ends_with("Story acceptance: Story-2\n"),
        "{retired}"
    );
    expect(
        &app,
        "Task-5 retired",
        &all("done", "ready-for-acceptance", "done"),
        &["- Inc-1: done", "- Inc-2: not done"],
        &[
            "- Req-1: implemented, verified, covering tasks Task-1 done, Task-3 done, Task-5 retired",
            "- Req-2: implemented, verified, covering tasks Task-2 done, Task-5 retired",
            "- Req-3: not implemented, not verified, covering tasks none",
        ],
    );

    let passed = accept(&app, "Story-2", "passed");
    assert_eq!(
        passed,
        "Story done: Story-2\nIncrement done: Inc-2\nPlan complete\n"
    );
    expect(
        &app,
        "plan complete",
        &all("done", "done", "done"),
        &["- Inc-1: done", "- Inc-2: done"],
        &[
            "- Req-1: implemented, verified, covering tasks Task-1 done, Task-3 done, Task-5 retired",
            "- Req-2: implemented, verified, covering tasks Task-2 done, Task-5 retired",
            "- Req-3: not implemented, not verified, covering tasks none",
        ],
    );

    // Reopening a done story derives it back to ready, reopens its increment,
    // and removes verified from the requirements it maps to.
    app.change(&["story", "reopen", "--id", "Story-1", "--recheck", "Req-2"]);
    expect(
        &app,
        "Story-1 reopened",
        &all("ready-for-acceptance", "done", "done"),
        &["- Inc-1: not done", "- Inc-2: done"],
        &[
            "- Req-1: implemented, not verified, covering tasks Task-1 done, Task-3 done, Task-5 retired",
            "- Req-2: implemented, not verified, covering tasks Task-2 done, Task-5 retired",
            "- Req-3: not implemented, not verified, covering tasks none",
        ],
    );
    assert_eq!(
        app.ok(&["next"]),
        "Story acceptance: Story-1\nRe-check: Req-2\n"
    );
}

/// Criterion-2 with Criterion-6: deferring and retiring stories derive their states,
/// retire their open tasks, and the coverage line names those tasks with their new state.
#[test]
fn wfst_story_00003_criterion_2_6_defer_and_retire_update_states_and_coverage() {
    let app = story_plan("s3_defer_retire");
    finish(&app, "Task-2");
    to(&app, "Task-5", "in-progress");
    app.change(&["story", "defer", "--id", "Story-2"]);
    app.change(&["story", "retire", "--id", "Story-1"]);
    expect(
        &app,
        "deferred and retired",
        &[
            ("Story-1", "retired"),
            ("Story-2", "deferred"),
            ("Story-3", "planned"),
        ],
        &["- Inc-1: not done"],
        &[
            "- Req-1: not implemented, not verified, covering tasks Task-1 retired, Task-3 planned, Task-5 retired",
            "- Req-2: not implemented, not verified, covering tasks Task-2 done, Task-5 retired",
            "- Req-3: not implemented, not verified, covering tasks none",
        ],
    );
    // Bringing Story-2 back to a new increment: its retired task stays retired and listed.
    app.change(&[
        "story",
        "bring-back",
        "--id",
        "Story-2",
        "--increment",
        "Inc-3",
    ]);
    assert_eq!(story_state(&app, "Story-2"), "ready-for-acceptance");
    assert_eq!(
        line_of(&app, "Requirement Coverage", "Req-2"),
        "- Req-2: not implemented, not verified, covering tasks Task-2 done, Task-5 retired"
    );
}

/// Criterion-4 with exact status codes: every attempt to set a derived story or increment
/// state is refused for the stated reason, and neither file changes.
#[test]
fn wfst_story_00003_criterion_4_direct_set_refused_with_exact_status() {
    let app = App::new("s3_criterion_4");
    approved_plan(&app);
    to(&app, "Task-1", "in-progress");
    let probes: [(&[&str], u16, &str); 18] = [
        (
            &[
                "story",
                "add",
                "--id",
                "Story-2",
                "--increment",
                "Inc-1",
                "--state",
                "done",
            ],
            400,
            "no flag --state",
        ),
        (
            &[
                "story",
                "add",
                "--id",
                "Story-2",
                "--increment",
                "Inc-1",
                "--acceptance",
                "passed",
            ],
            400,
            "no flag --acceptance",
        ),
        (
            &["story", "reopen", "--id", "Story-1", "--state", "done"],
            400,
            "no flag --state",
        ),
        (
            &[
                "story",
                "bring-back",
                "--id",
                "Story-1",
                "--increment",
                "Inc-1",
                "--to",
                "done",
            ],
            400,
            "no flag --to",
        ),
        (
            &["story", "set", "--id", "Story-1", "--to", "done"],
            400,
            "unknown command 'story set'",
        ),
        (
            &["story", "state", "--id", "Story-1", "--to", "done"],
            400,
            "unknown command 'story state'",
        ),
        (
            &["story", "accept", "--id", "Story-1"],
            400,
            "unknown command 'story accept'",
        ),
        (
            &["increment", "done", "--id", "Inc-1"],
            400,
            "unknown command 'increment done'",
        ),
        (
            &["increment", "state", "--id", "Inc-1", "--to", "done"],
            400,
            "unknown command 'increment state'",
        ),
        (
            &["task", "update", "--id", "Task-1", "--state", "done"],
            400,
            "no flag --state",
        ),
        (
            &["task", "update", "--id", "Task-1", "--story-state", "done"],
            400,
            "no flag --story-state",
        ),
        (
            &["task", "state", "--id", "Story-1", "--to", "done"],
            404,
            "task Story-1 does not exist",
        ),
        (
            &["task", "state", "--id", "Inc-1", "--to", "done"],
            404,
            "task Inc-1 does not exist",
        ),
        (
            &[
                "acceptance",
                "record",
                "--story",
                "Story-1",
                "--result",
                "passed",
            ],
            409,
            "needs ready-for-acceptance",
        ),
        (
            &[
                "acceptance",
                "record",
                "--story",
                "Story-1",
                "--result",
                "failed",
            ],
            409,
            "needs ready-for-acceptance",
        ),
        (
            &[
                "acceptance",
                "record",
                "--story",
                "Inc-1",
                "--result",
                "passed",
            ],
            404,
            "story Inc-1 does not exist",
        ),
        (
            &[
                "acceptance",
                "record",
                "--story",
                "Story-1",
                "--result",
                "ready-for-acceptance",
            ],
            400,
            "is not passed or failed",
        ),
        (
            &[
                "acceptance",
                "record",
                "--story",
                "Story-1",
                "--result",
                "done",
            ],
            400,
            "is not passed or failed",
        ),
    ];
    for (n, (probe, status, reason)) in probes.iter().enumerate() {
        let request = format!("Probe-{n}");
        let mut args = probe.to_vec();
        args.extend(["--request", request.as_str()]);
        let outcome = app.refused(&args, *status);
        let first = outcome.stderr.lines().next().unwrap();
        assert!(first.contains(reason), "{probe:?}: {first}");
    }
    assert_eq!(story_state(&app, "Story-1"), "in-progress");
    assert_eq!(section(&app, "Increments"), ["- Inc-1: not done"]);
    // No offered command, in the help text, names a story or increment state.
    let help = devtools::cli::run(&["help".into()], cli_support::TODAY);
    assert_eq!(help.exit, 0, "{}", help.stderr);
    let help = help.stdout;
    for word in [
        "story state",
        "story set",
        "planstatemachine increment",
        "--state",
        "--acceptance",
    ] {
        assert!(!help.contains(word), "help offers {word}: {help}");
    }
}

/// Criterion-5 with WFST-FR-00204: the complete matrix of requirement status changes,
/// each allowed change accepted and each other refused with 409 Conflict.
#[test]
fn wfst_story_00003_criterion_5_wfst_fr_00204_complete_transition_matrix() {
    let app = App::new("s3_criterion_5");
    req(&app, "Req-0", "draft");
    req(&app, "Req-0", "approved");
    let paths: [(&str, &[&str]); 5] = [
        ("none", &[]),
        ("draft", &["draft"]),
        ("approved", &["draft", "approved"]),
        ("superseded", &["draft", "approved", "superseded"]),
        ("retired", &["draft", "retired"]),
    ];
    let allowed = [
        ("none", "draft"),
        ("draft", "approved"),
        ("draft", "retired"),
        ("approved", "draft"),
        ("approved", "superseded"),
        ("approved", "retired"),
    ];
    let status_args = |id: &str, status: &str| -> Vec<String> {
        let mut args: Vec<String> = [
            "req",
            "status",
            "--by",
            "architect",
            "--id",
            id,
            "--status",
            status,
        ]
        .map(ToOwned::to_owned)
        .to_vec();
        if status == "superseded" {
            args.extend(["--replaced-by".to_owned(), "Req-0".to_owned()]);
        }
        args
    };
    let mut n = 0;
    let mut checked = 0;
    for (from, path) in paths {
        for target in ["draft", "approved", "superseded", "retired"] {
            n += 1;
            let id = format!("Req-{n}");
            for status in path {
                let args = status_args(&id, status);
                app.change(&args.iter().map(String::as_str).collect::<Vec<_>>());
            }
            let mut args = status_args(&id, target);
            args.extend(["--request".to_owned(), format!("Matrix-{n}")]);
            let args: Vec<&str> = args.iter().map(String::as_str).collect();
            if allowed.contains(&(from, target)) {
                app.ok(&args);
                assert!(
                    app.state_text()
                        .contains(&format!("requirement\tid={id}\tstatus={target}")),
                    "{from} to {target}"
                );
            } else {
                let outcome = app.refused(&args, 409);
                assert!(
                    outcome.stderr.contains(&format!(
                        "cannot change from {}",
                        if from == "none" { "no status" } else { from }
                    )),
                    "{from} to {target}: {}",
                    outcome.stderr
                );
            }
            checked += 1;
        }
    }
    assert_eq!(checked, 20);
    // WFST-FR-00050: only the four statuses exist; the refusal names the refused value and
    // the four statuses, and Req-0 keeps its status (Nit-1 of the last acceptance review).
    let req_0 = "requirement\tid=Req-0\tstatus=approved";
    assert!(app.state_text().contains(req_0), "{}", app.state_text());
    for bad in ["implemented", "verified", "done", "Approved"] {
        let outcome = app.refused(
            &[
                "req",
                "status",
                "--by",
                "architect",
                "--id",
                "Req-0",
                "--status",
                bad,
                "--request",
                "Bad",
            ],
            400,
        );
        let first = outcome.stderr.lines().next().unwrap();
        assert_eq!(
            first,
            format!(
                "400 Bad Request: flag --status: unknown requirement status '{bad}'; \
                 expected draft, approved, superseded, or retired"
            )
        );
        assert!(app.state_text().contains(req_0), "{bad}");
        assert!(
            !app.state_text().contains(&format!("status={bad}")),
            "{bad}"
        );
    }
}

/// WFST-FR-00096, exact answer: a ready story that depends on a deferred story is blocked,
/// and the answer names the dependency with its deferred state.
#[test]
fn wfst_fr_00096_deferred_dependency_blocks_acceptance_exactly() {
    let app = App::new("s3_fr96");
    approved_plan(&app);
    finish(&app, "Task-1");
    app.change(&[
        "story",
        "add",
        "--id",
        "Story-2",
        "--increment",
        "Inc-1",
        "--depends",
        "Story-1",
    ]);
    app.change(&["story", "defer", "--id", "Story-1"]);
    assert_eq!(story_state(&app, "Story-2"), "ready-for-acceptance");
    assert_eq!(
        app.ok(&["next"]),
        "Plan waiting\nBlocked story: Story-2\tdepends on: Story-1 deferred\n"
    );
}

/// Security: a caller that may not change the state cannot drive a derived state,
/// and IDs that try to inject into the one-line coverage are refused without a change.
/// Each refusal is checked for its status code, its message, and the unchanged task state,
/// story state, and coverage line (Nit-1 of the last acceptance review).
#[test]
fn wfst_story_00003_security_callers_and_coverage_line_injection() {
    let app = App::new("s3_security");
    approved_plan(&app);
    finish(&app, "Task-1");
    let task_state = |app: &App| field(&app.ok(&["task", "show", "--id", "Task-1"]), "State");
    for (n, caller) in [
        "developer",
        "tester",
        "reviewer",
        "product-owner",
        "Orchestrator",
    ]
    .iter()
    .enumerate()
    {
        let request = format!("Caller-{n}");
        let (caller, request) = (*caller, request.as_str());
        let expected = format!(
            "403 Forbidden: caller '{caller}' may not change the state; \
             --by must be one of orchestrator, planner, architect"
        );
        for args in [
            [
                "acceptance",
                "record",
                "--by",
                caller,
                "--story",
                "Story-1",
                "--result",
                "passed",
                "--request",
                request,
            ],
            [
                "task",
                "state",
                "--by",
                caller,
                "--id",
                "Task-1",
                "--to",
                "retired",
                "--request",
                request,
            ],
        ] {
            let outcome = app.refused(&args, 403);
            assert_eq!(outcome.stderr, format!("{expected}\n"), "{args:?}");
            assert_eq!(story_state(&app, "Story-1"), "ready-for-acceptance");
            assert_eq!(task_state(&app), ["done"]);
        }
    }
    let before = line_of(&app, "Requirement Coverage", "Req-1");
    for (n, (id, reason)) in [
        (
            "Task-9\n- Req-1: implemented, verified",
            "only letters, digits, '.', '_', and '-' are allowed",
        ),
        (
            "Task-9, Task-1 done",
            "only letters, digits, '.', '_', and '-' are allowed",
        ),
        ("../../etc/passwd", "must start with a letter or digit"),
        (
            "Task-9;rm -rf x",
            "only letters, digits, '.', '_', and '-' are allowed",
        ),
        (
            "<script>Task-9</script>",
            "must start with a letter or digit",
        ),
        (
            "Task-9' OR '1'='1",
            "only letters, digits, '.', '_', and '-' are allowed",
        ),
    ]
    .iter()
    .enumerate()
    {
        let request = format!("Inject-{n}");
        for (flag, kind, task, covers) in [
            ("id", "task ID", *id, "Req-1"),
            ("covers", "requirement ID", "Task-9", *id),
        ] {
            let outcome = app.refused(
                &[
                    "task",
                    "add",
                    "--id",
                    task,
                    "--story",
                    "Story-1",
                    "--kind",
                    "story",
                    "--increment",
                    "Inc-1",
                    "--covers",
                    covers,
                    "--request",
                    &request,
                ],
                400,
            );
            // One line only: an injected line feed is escaped, never written raw.
            assert_eq!(outcome.stderr.lines().count(), 1, "{}", outcome.stderr);
            let first = outcome.stderr.lines().next().unwrap();
            assert!(
                first.starts_with(&format!("400 Bad Request: flag --{flag}: invalid {kind} '")),
                "{first}"
            );
            assert!(first.ends_with(&format!("': {reason}")), "{first}");
            assert!(!app.state_text().contains("Task-9"), "{id}");
            assert_eq!(line_of(&app, "Requirement Coverage", "Req-1"), before);
        }
    }
    assert_eq!(
        before,
        "- Req-1: implemented, not verified, covering tasks Task-1 done"
    );
    assert_eq!(story_state(&app, "Story-1"), "ready-for-acceptance");
    assert_eq!(task_state(&app), ["done"]);
}

/// Runs one accepted state-changing command and checks the output order of WFST-AR-00159
/// and WFST-AR-00160: no result line for a command of this story, WFST-AR-00161, then the gate
/// lines, each `Story done` before each `Increment done`, then the next work answer alone.
/// Returns the gate lines.
fn gates_then_next(app: &App, args: &[&str]) -> Vec<String> {
    let output = app.change(args);
    let next = app.ok(&["next"]);
    let gates = output
        .strip_suffix(next.as_str())
        .unwrap_or_else(|| panic!("{args:?}: {output:?} does not end with {next:?}"));
    let gates: Vec<String> = gates.lines().map(ToOwned::to_owned).collect();
    let increments = gates
        .iter()
        .position(|line| line.starts_with("Increment done: "))
        .unwrap_or(gates.len());
    for (n, line) in gates.iter().enumerate() {
        let prefix = if n < increments {
            "Story done: "
        } else {
            "Increment done: "
        };
        assert!(
            line.starts_with(prefix),
            "{args:?}: not a gate line: {line:?}"
        );
    }
    gates
}

/// Re-check WFST-AR-00159, with WFST-AR-00160 and WFST-AR-00161, which replace WFST-AR-00005
/// and WFST-AR-00063: every state-changing command that WFST-STORY-00003 uses writes no result
/// line, then its gate lines, then one next work answer; read-only commands write the requested
/// data alone; and the result line of `finding record` stands before the next work answer.
#[test]
fn wfst_ar_00159_recheck_story_commands_write_gate_lines_then_next_work() {
    let app = App::new("s3_ar_00159");
    let none: Vec<String> = Vec::new();
    for (id, status) in [
        ("Req-1", "draft"),
        ("Req-1", "approved"),
        ("Req-2", "draft"),
        ("Req-2", "approved"),
    ] {
        let args = [
            "req",
            "status",
            "--by",
            "architect",
            "--id",
            id,
            "--status",
            status,
        ];
        assert_eq!(gates_then_next(&app, &args), none);
    }
    for (story, increment) in [("Story-1", "Inc-1"), ("Story-2", "Inc-2")] {
        let args = ["story", "add", "--id", story, "--increment", increment];
        assert_eq!(gates_then_next(&app, &args), none);
    }
    for (task, story, increment) in [
        ("Task-1", "Story-1", "Inc-1"),
        ("Task-2", "Story-2", "Inc-2"),
    ] {
        let args = [
            "task",
            "add",
            "--id",
            task,
            "--story",
            story,
            "--kind",
            "story",
            "--increment",
            increment,
            "--covers",
            "Req-1",
        ];
        assert_eq!(gates_then_next(&app, &args), none);
    }
    let approve = [
        "answer",
        "record",
        "--by",
        "orchestrator",
        "--item",
        "plan",
        "--agent",
        "orchestrator",
        "--question",
        "Approve the plan?",
        "--answer",
        "Yes.",
        "--approves-plan",
    ];
    assert_eq!(gates_then_next(&app, &approve), none);
    for state in ["in-progress", "verified", "done"] {
        let args = [
            "task",
            "state",
            "--by",
            "orchestrator",
            "--id",
            "Task-1",
            "--to",
            state,
        ];
        assert_eq!(gates_then_next(&app, &args), none);
    }
    assert_eq!(app.ok(&["next"]), "Story acceptance: Story-1\n");
    let record = |result: &'static str| {
        [
            "acceptance",
            "record",
            "--by",
            "orchestrator",
            "--story",
            "Story-1",
            "--result",
            result,
            "--test-file",
            "tests/synthetic.rs",
        ]
    };
    assert_eq!(gates_then_next(&app, &record("failed")), none);
    let story_and_increment = ["Story done: Story-1", "Increment done: Inc-1"];
    assert_eq!(
        gates_then_next(&app, &record("passed")),
        story_and_increment
    );
    let reopen = ["story", "reopen", "--id", "Story-1", "--recheck", "Req-1"];
    assert_eq!(gates_then_next(&app, &reopen), none);
    assert_eq!(
        app.ok(&["next"]),
        "Story acceptance: Story-1\nRe-check: Req-1\n"
    );
    assert_eq!(
        gates_then_next(&app, &record("passed")),
        story_and_increment
    );
    let update = ["task", "update", "--id", "Task-2", "--covers", "Req-2"];
    assert_eq!(gates_then_next(&app, &update), none);
    gates_then_next(&app, &["story", "defer", "--id", "Story-2"]);
    let bring_back = [
        "story",
        "bring-back",
        "--id",
        "Story-2",
        "--increment",
        "Inc-2",
    ];
    assert_eq!(gates_then_next(&app, &bring_back), none);
    assert_eq!(
        gates_then_next(&app, &["story", "retire", "--id", "Story-2"]),
        none // WFST-FR-00192: an increment of retired stories only raises no gate.
    );
    // A retirement that leaves only done stories in Inc-1 raises its gate before the answer.
    let add = ["story", "add", "--id", "Story-3", "--increment", "Inc-1"];
    assert_eq!(gates_then_next(&app, &add), none);
    assert_eq!(
        gates_then_next(&app, &["story", "retire", "--id", "Story-3"]),
        ["Increment done: Inc-1"]
    );
    let supersede = [
        "req",
        "status",
        "--by",
        "architect",
        "--id",
        "Req-1",
        "--status",
        "superseded",
        "--replaced-by",
        "Req-2",
    ];
    assert_eq!(gates_then_next(&app, &supersede), none);

    // A command with a result line, WFST-AR-00161: the result line comes first.
    let output = app.change(&[
        "finding",
        "record",
        "--by",
        "orchestrator",
        "--agent",
        "tester",
        "--item",
        "Story-1",
        "--location",
        "src/synthetic.rs, fn synthetic",
        "--text",
        "Synthetic finding",
    ]);
    let next = app.ok(&["next"]);
    let (result, rest) = output.split_once('\n').unwrap();
    assert!(result.starts_with("Finding: Finding-1"), "{output}");
    assert_eq!(rest, next, "{output}");

    // Read-only commands of this story write the requested data alone.
    let story = app.ok(&["story", "show", "--id", "Story-1"]);
    assert!(story.starts_with("Story: Story-1\n"), "{story}");
    let task = app.ok(&["task", "show", "--id", "Task-1"]);
    assert!(task.starts_with("Task: Task-1\n"), "{task}");
    for output in [&story, &task] {
        for line in output.lines() {
            assert!(
                !line.starts_with("Story done: ")
                    && !line.starts_with("Increment done: ")
                    && !line.starts_with("Finding: ")
                    && line != next.trim_end(),
                "{output}"
            );
        }
    }
    assert_eq!(app.ok(&["report"]), report(&app));
}
