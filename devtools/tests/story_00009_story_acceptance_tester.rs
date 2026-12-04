//! Story acceptance tests of WFST-STORY-00009, migration, by the tester.
//!
//! Every command runs through the real `planstatemachine` binary, one process per command,
//! the way the planner runs the migration.
//! Requirements, in `devtools/docs/REQUIREMENTS.md`: WFST-AR-00091, WFST-AR-00092,
//! WFST-AR-00152, WFST-FR-00061, WFST-FR-00180 to WFST-FR-00190, and WFST-FR-00194,
//! for WFST-STORY-00009-Criterion-1 and Criterion-2 in `devtools/docs/USER_STORIES.md`.
//! Re-checks of the acceptance pass: WFST-AR-00157 and WFST-AR-00158, the covering tasks on
//! the coverage line, and WFST-AR-00159 and WFST-AR-00161, the result line of `import`.
//! Each test name starts with the story or requirement ID it verifies.
//! Tests marked `ignore` prove an open defect; run them with `cargo test -- --ignored`.
//! All data is synthetic, other than the read-only inspection of the `gui_editor` plan
//! files for WFST-AR-00152.

mod cli_support;

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use cli_support::App;
use devtools::{report, store};

/// The result of one binary run.
struct Run {
    exit: i32,
    stdout: String,
    stderr: String,
}

/// Runs the binary with `--app` of the given application appended.
fn run(app: &App, args: &[&str]) -> Run {
    let mut all: Vec<OsString> = args.iter().map(OsString::from).collect();
    all.extend(["--app".into(), app.path().into_os_string()]);
    let output = Command::new(env!("CARGO_BIN_EXE_planstatemachine"))
        .args(&all)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    Run {
        exit: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    }
}

fn read(app: &App, args: &[&str]) -> String {
    let outcome = run(app, args);
    assert_eq!(outcome.exit, 0, "{args:?}: {}", outcome.stderr);
    assert!(outcome.stderr.is_empty(), "{args:?}: {}", outcome.stderr);
    outcome.stdout
}

fn import(app: &App, file: &Path, request: &str) -> Run {
    run(
        app,
        &[
            "import",
            "--file",
            &file.display().to_string(),
            "--request",
            request,
            "--by",
            "planner",
        ],
    )
}

fn import_ok(app: &App, file: &Path) -> String {
    let outcome = import(app, file, "Story9-import");
    assert_eq!(outcome.exit, 0, "{}", outcome.stderr);
    assert!(outcome.stderr.is_empty(), "{}", outcome.stderr);
    outcome.stdout
}

fn write_file(app: &App, name: &str, lines: &[String]) -> PathBuf {
    let path = app.root.join(name);
    fs::write(&path, joined(lines)).unwrap();
    path
}

fn joined(lines: &[String]) -> String {
    lines.iter().map(|line| format!("{line}\n")).collect()
}

fn rec(fields: &[&str]) -> String {
    fields.join("\t")
}

/// A migrated plan with every item kind of WFST-STORY-00009-Criterion-1:
/// two increments, active, deferred, and retired stories, a task in every task state,
/// a pending question, two answers, and a finding.
/// Tasks are recorded out of plan order and out of ID order, for WFST-AR-00158.
fn migrated_plan() -> Vec<String> {
    vec![
        "planstatemachine-state 1".to_owned(),
        rec(&["increment", "id=Inc-1"]),
        rec(&["increment", "id=Inc-2"]),
        rec(&["requirement", "id=Req-1", "status=approved"]),
        rec(&["requirement", "id=Req-2", "status=approved"]),
        rec(&["requirement", "id=Req-3", "status=draft"]),
        rec(&["requirement", "id=Req-4", "status=approved"]),
        rec(&[
            "story",
            "id=Story-1",
            "increment=Inc-1",
            "placement=active",
            "acceptance=pending",
            "failed=0",
        ]),
        rec(&[
            "story",
            "id=Story-2",
            "increment=Inc-2",
            "placement=active",
            "acceptance=pending",
            "failed=1",
            "depends=Story-1",
        ]),
        rec(&[
            "story",
            "id=Story-3",
            "placement=deferred",
            "acceptance=pending",
            "failed=0",
        ]),
        rec(&[
            "story",
            "id=Story-4",
            "increment=Inc-2",
            "placement=retired",
            "acceptance=pending",
            "failed=0",
        ]),
        rec(&[
            "task",
            "id=Task-9",
            "story=Story-2",
            "kind=story",
            "increment=Inc-2",
            "covers=Req-1",
            "state=planned",
        ]),
        rec(&[
            "task",
            "id=Task-3",
            "story=Story-1",
            "kind=story",
            "increment=Inc-1",
            "covers=Req-1,Req-4",
            "done-when=Criterion-1",
            "state=done",
        ]),
        rec(&[
            "task",
            "id=Task-11",
            "story=Story-2",
            "kind=defect",
            "increment=Inc-2",
            "covers=Req-1",
            "state=retired",
        ]),
        rec(&[
            "task",
            "id=Task-10",
            "story=Story-1",
            "kind=story",
            "increment=Inc-1",
            "covers=Req-1",
            "state=in-progress",
        ]),
        rec(&[
            "task",
            "id=Task-12",
            "story=Story-1",
            "kind=story",
            "increment=Inc-1",
            "state=verified",
        ]),
        rec(&[
            "task",
            "id=Task-13",
            "story=Story-2",
            "kind=story",
            "increment=Inc-2",
            "depends=Task-9",
            "state=waiting",
            "wait=Waits for the vendor",
        ]),
        rec(&[
            "question",
            "id=Q-7",
            "item=Task-9",
            "text=Split the task?",
            "options=yes,no",
            "default=no",
        ]),
        rec(&[
            "answer",
            "date=2025-05-06",
            "agent=planner",
            "item=plan",
            "approves=yes",
            "question=Approve the plan?",
            "text=Approved in the old plan.",
        ]),
        rec(&[
            "answer",
            "date=2025-05-07",
            "agent=orchestrator",
            "item=Task-12",
            "question-id=Q-6",
            "approves=no",
            "question=Keep Task-12?",
            "text=Keep it.",
        ]),
        rec(&[
            "finding",
            "id=Finding-1",
            "date=2025-05-08",
            "agent=tester",
            "item=Task-3",
            r"location=src/a.rs\, fn load",
            "text=Token in the log",
            "status=open",
        ]),
    ]
}

/// The task states of the migrated plan, by task ID.
const TASK_STATES: [(&str, &str); 6] = [
    ("Task-3", "done"),
    ("Task-9", "planned"),
    ("Task-10", "in-progress"),
    ("Task-11", "retired"),
    ("Task-12", "verified"),
    ("Task-13", "waiting"),
];

// WFST-STORY-00009-Criterion-1, WFST-FR-00180, WFST-FR-00181, WFST-FR-00188.

#[test]
fn wfst_story_00009_criterion_1_every_item_is_in_the_state_with_id_and_state() {
    let app = App::new("story9_c1_items");
    let file = write_file(&app, "plan_import.txt", &migrated_plan());
    let output = import_ok(&app, &file);
    assert!(
        output.starts_with(
            "Imported: 4 stories, 6 tasks, 4 requirements, 2 answers, 1 questions, 1 findings\n"
        ),
        "{output}"
    );

    // The state file holds every item of the import, with its ID and state.
    let saved = store::read(&app.state_text()).unwrap();
    let imported = store::read_import(&joined(&migrated_plan())).unwrap();
    assert_eq!(saved.stories(), imported.stories());
    assert_eq!(saved.tasks(), imported.tasks());
    assert_eq!(saved.requirements(), imported.requirements());
    assert_eq!(saved.questions(), imported.questions());
    assert_eq!(saved.answers(), imported.answers());
    assert_eq!(saved.findings(), imported.findings());
    let state_text = app.state_text();
    let increments: Vec<&str> = state_text
        .lines()
        .filter_map(|line| line.strip_prefix("increment\tid="))
        .map(|id| id.split('\t').next().unwrap())
        .collect();
    assert_eq!(increments, ["Inc-1", "Inc-2"]);

    // A later session reads each item back through the read-only commands.
    for (task, state) in TASK_STATES {
        let shown = read(&app, &["task", "show", "--id", task]);
        assert!(shown.contains(&format!("Task: {task}\n")), "{shown}");
        assert!(shown.contains(&format!("State: {state}\n")), "{shown}");
    }
    assert!(
        read(&app, &["task", "show", "--id", "Task-13"])
            .contains("Wait reason: Waits for the vendor\n")
    );
    for (story, state) in [
        ("Story-1", "in-progress"),
        ("Story-3", "deferred"),
        ("Story-4", "retired"),
    ] {
        let shown = read(&app, &["story", "show", "--id", story]);
        assert!(shown.contains(&format!("Story: {story}\n")), "{shown}");
        assert!(shown.contains(&format!("State: {state}\n")), "{shown}");
        assert!(!shown.contains("Increment: Inc-9"), "{shown}");
    }
    let story_2 = read(&app, &["story", "show", "--id", "Story-2"]);
    assert!(story_2.contains("Increment: Inc-2\n"), "{story_2}");
    assert!(
        story_2.contains("Failed acceptance passes: 1\n"),
        "{story_2}"
    );
    assert!(story_2.contains("Depends on: Story-1\n"), "{story_2}");
    assert!(story_2.contains("Acceptance: pending\n"), "{story_2}");
    let questions = read(&app, &["question", "list"]);
    assert!(questions.contains("Q-7"), "{questions}");
    assert!(questions.contains("Split the task?"), "{questions}");
    // WFST-FR-00188: the answer dates of the old plan stay.
    let plan_answers = read(&app, &["answer", "find", "--item", "plan"]);
    assert!(plan_answers.contains("2025-05-06"), "{plan_answers}");
    assert!(
        plan_answers.contains("Approved in the old plan."),
        "{plan_answers}"
    );
    let task_answers = read(&app, &["answer", "find", "--item", "Task-12"]);
    assert!(task_answers.contains("2025-05-07"), "{task_answers}");
    let findings = read(
        &app,
        &[
            "finding",
            "find",
            "--location",
            "src/a.rs, fn load",
            "--text",
            "Token in the log",
        ],
    );
    assert!(findings.contains("Finding-1"), "{findings}");
    assert!(findings.contains("2025-05-08"), "{findings}");

    // The status report lists every increment, story, and task.
    let shown = read(&app, &["report"]);
    assert_eq!(fs::read_to_string(app.report()).unwrap(), shown);
    for id in [
        "Inc-1", "Inc-2", "Story-1", "Story-2", "Story-3", "Story-4", "Q-7",
    ] {
        assert!(shown.contains(id), "{id} missing from the report");
    }
    for (task, state) in TASK_STATES {
        let line = format!("\n- {task}: {state}, ");
        assert!(shown.contains(&line), "{task} missing from the report");
    }
}

/// WFST-STORY-00009-Criterion-1 and WFST-AR-00152, by inspection of the `gui_editor` plan:
/// every increment, story, task, answer, and pending question of the import file that the
/// planner prepared from `gui_editor/docs/PLAN.md` is in `gui_editor/docs/PLAN_STATE.txt`,
/// with its ID, and with its imported task state unless a later request changed the task.
/// The test reads the two files only, and runs no command on the `gui_editor` state.
#[test]
fn wfst_ar_00152_gui_editor_state_holds_every_item_of_the_gui_editor_plan() {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../gui_editor/docs");
    let import_text = fs::read_to_string(docs.join("plan_import.txt")).unwrap();
    let state_text = fs::read_to_string(docs.join("PLAN_STATE.txt")).unwrap();
    let imported = store::read_import(&import_text).unwrap();
    let state = store::read(&state_text).unwrap();

    // The first request is the import of that file; later requests may change tasks.
    let requests: Vec<&str> = state_text
        .lines()
        .filter(|line| line.starts_with("request\t"))
        .collect();
    assert!(
        requests[0].contains("\tcommand=import,") && requests[0].contains("plan_import.txt"),
        "{}",
        requests[0]
    );
    let changed_later: BTreeSet<String> = requests[1..]
        .iter()
        .filter(|line| {
            line.contains("command=task,state,") || line.contains("command=task,update,")
        })
        .filter_map(|line| {
            let after = line.split(",--id,").nth(1)?;
            Some(after.split([',', '\t']).next()?.to_owned())
        })
        .collect();

    let increments = |text: &str| -> Vec<String> {
        text.lines()
            .filter_map(|line| line.strip_prefix("increment\t"))
            .flat_map(|fields| fields.split('\t'))
            .filter_map(|field| field.strip_prefix("id="))
            .map(str::to_owned)
            .collect()
    };
    let imported_increments = increments(&import_text);
    assert!(!imported_increments.is_empty());
    assert_eq!(
        increments(&state_text)[..imported_increments.len()],
        imported_increments[..]
    );

    for story in imported.stories() {
        let saved = state
            .stories()
            .iter()
            .find(|saved| saved.id == story.id)
            .unwrap_or_else(|| panic!("{} missing", story.id));
        assert_eq!(saved.placement, story.placement, "{}", story.id);
        assert_eq!(saved.acceptance, story.acceptance, "{}", story.id);
    }
    for task in imported.tasks() {
        let saved = state
            .tasks()
            .iter()
            .find(|saved| saved.id == task.id)
            .unwrap_or_else(|| panic!("{} missing", task.id));
        assert_eq!(saved.story, task.story, "{}", task.id);
        if !changed_later.contains(&task.id.to_string()) {
            assert_eq!(saved.state, task.state, "{}", task.id);
        }
    }
    for question in imported.questions() {
        assert!(state.questions().contains(question), "{}", question.id);
    }
    assert_eq!(
        state.answers()[..imported.answers().len()],
        imported.answers()[..],
        "imported answers changed or reordered"
    );

    // Every task and story ID that `gui_editor/docs/PLAN.md` names is in the state file.
    let plan_text = fs::read_to_string(docs.join("PLAN.md")).unwrap();
    let task_ids: BTreeSet<String> = state.tasks().iter().map(|t| t.id.to_string()).collect();
    let story_ids: BTreeSet<String> = state.stories().iter().map(|s| s.id.to_string()).collect();
    for word in plan_text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')) {
        if word.starts_with("Task-") && word[5..].chars().all(|c| c.is_ascii_digit()) {
            assert!(task_ids.contains(word), "{word} of PLAN.md missing");
        }
        if word.starts_with("GEDT-STORY-") {
            assert!(story_ids.contains(word), "{word} of PLAN.md missing");
        }
    }
}

// WFST-STORY-00009-Criterion-2, WFST-FR-00061, WFST-FR-00183, WFST-FR-00184.

/// Import files that the tool cannot map, each with the line and the item it must name.
fn unmappable() -> Vec<(&'static str, usize, &'static str, String)> {
    let with = |line: usize, record: String| {
        let mut lines = migrated_plan();
        lines[line - 1] = record;
        joined(&lines)
    };
    let task_9 = |extra: &str| {
        let mut fields = vec![
            "task",
            "id=Task-9",
            "story=Story-2",
            "kind=story",
            "increment=Inc-2",
            "covers=Req-1",
            "state=planned",
        ];
        fields.push(extra);
        rec(&fields)
    };
    vec![
        (
            "dependency on a task not in the input",
            12,
            "Task-99",
            with(12, task_9("depends=Task-99")),
        ),
        (
            "dependency on a story not in the input",
            8,
            "Story-99",
            with(
                8,
                rec(&[
                    "story",
                    "id=Story-1",
                    "increment=Inc-1",
                    "placement=active",
                    "acceptance=pending",
                    "failed=0",
                    "depends=Story-99",
                ]),
            ),
        ),
        (
            "task of a story not in the input",
            12,
            "Story-77",
            with(
                12,
                rec(&[
                    "task",
                    "id=Task-9",
                    "story=Story-77",
                    "kind=story",
                    "increment=Inc-2",
                    "state=planned",
                ]),
            ),
        ),
        (
            "increment without an increment record",
            8,
            "Inc-5",
            with(
                8,
                rec(&[
                    "story",
                    "id=Story-1",
                    "increment=Inc-5",
                    "placement=active",
                    "acceptance=pending",
                    "failed=0",
                ]),
            ),
        ),
        (
            "unknown task state",
            12,
            "blocked",
            with(
                12,
                rec(&[
                    "task",
                    "id=Task-9",
                    "story=Story-2",
                    "kind=story",
                    "increment=Inc-2",
                    "state=blocked",
                ]),
            ),
        ),
        (
            "unknown record type",
            2,
            "milestone",
            with(2, rec(&["milestone", "id=Inc-1"])),
        ),
        (
            "finding on a requirement",
            21,
            "Req-1",
            with(
                21,
                rec(&[
                    "finding",
                    "id=Finding-1",
                    "date=2025-05-08",
                    "agent=tester",
                    "item=Req-1",
                    r"location=src/a.rs\, fn load",
                    "text=Token in the log",
                    "status=open",
                ]),
            ),
        ),
        (
            "covered ID that is not a requirement",
            12,
            "Req-404",
            with(12, task_9("covers=Req-404").replace("\tcovers=Req-1", "")),
        ),
    ]
}

#[test]
fn wfst_story_00009_criterion_2_unmappable_item_is_refused_with_the_item_named() {
    for (case, line, item, text) in unmappable() {
        let app = App::new("story9_c2_refused");
        // A state file that holds no record takes an import, WFST-FR-00185,
        // so the test proves that a refusal leaves even that file byte for byte.
        fs::write(app.state(), "planstatemachine-state 1\n").unwrap();
        let file = app.root.join("plan_import.txt");
        fs::write(&file, &text).unwrap();
        let outcome = import(&app, &file, "Story9-import");
        assert_eq!(outcome.exit, 4, "{case}: {}", outcome.stderr);
        assert!(outcome.stdout.is_empty(), "{case}: {}", outcome.stdout);
        let first = outcome.stderr.lines().next().unwrap();
        assert!(
            first.starts_with(&format!(
                "422 Unprocessable Content: import file line {line}: "
            )),
            "{case}: {first}"
        );
        assert!(
            first.contains(item),
            "{case}: the item is not named: {first}"
        );
        assert_eq!(app.state_text(), "planstatemachine-state 1\n", "{case}");
        assert!(!app.report().exists(), "{case}");
        assert_eq!(fs::read_to_string(&file).unwrap(), text, "{case}");
        // The refused request ID is free for the corrected import, WFST-FR-00005.
        let good = write_file(&app, "plan_fixed.txt", &migrated_plan());
        assert_eq!(import(&app, &good, "Story9-import").exit, 0, "{case}");
    }
}

/// WFST-STORY-00009-Criterion-2: a refusal on the last line of a large import leaves a
/// missing state file missing, so no partly imported plan stays.
#[test]
fn wfst_story_00009_criterion_2_refusal_on_the_last_line_imports_nothing() {
    let app = App::new("story9_c2_last_line");
    let mut lines = migrated_plan();
    lines.truncate(7);
    for number in 1..=300 {
        lines.push(rec(&[
            "story",
            &format!("id=Story-{number}"),
            "increment=Inc-1",
            "placement=active",
            "acceptance=pending",
            "failed=0",
        ]));
    }
    lines.push(rec(&[
        "task",
        "id=Task-1",
        "story=Story-1",
        "kind=story",
        "increment=Inc-1",
        "depends=Task-404",
        "state=planned",
    ]));
    let file = write_file(&app, "plan_import.txt", &lines);
    let outcome = import(&app, &file, "Story9-import");
    assert_eq!(outcome.exit, 4, "{}", outcome.stderr);
    assert!(
        outcome.stderr.contains("import file line 308: "),
        "{}",
        outcome.stderr
    );
    assert!(outcome.stderr.contains("Task-404"), "{}", outcome.stderr);
    assert_eq!(app.tree(), vec!["app", "app/docs", "plan_import.txt"]);
    assert_eq!(read(&app, &["revision"]), "Revision: 0\n");
}

// Re-check WFST-AR-00159 and WFST-AR-00161, with WFST-AR-00160 and WFST-FR-00189:
// the output of `import`, and of the read-only commands that a later session runs.

#[test]
fn wfst_ar_00159_wfst_ar_00161_import_writes_one_result_line_then_the_next_work_answer() {
    let app = App::new("story9_recheck_output");
    let mut lines = migrated_plan();
    // A finished story and increment come in without a gate line, WFST-FR-00193.
    lines.insert(3, rec(&["increment", "id=Inc-0"]));
    lines.insert(
        8,
        rec(&[
            "story",
            "id=Story-0",
            "increment=Inc-0",
            "placement=active",
            "acceptance=passed",
            "failed=0",
        ]),
    );
    lines.insert(
        13,
        rec(&[
            "task",
            "id=Task-0",
            "story=Story-0",
            "kind=story",
            "increment=Inc-0",
            "state=done",
        ]),
    );
    let file = write_file(&app, "plan_import.txt", &lines);
    let output = import_ok(&app, &file);
    let next = read(&app, &["next"]);
    assert_eq!(
        output,
        format!(
            "Imported: 5 stories, 7 tasks, 4 requirements, 2 answers, 1 questions, 1 findings\n{next}"
        )
    );
    assert_eq!(output.matches("Imported:").count(), 1, "{output}");
    assert!(!output.contains("Story done"), "{output}");
    assert!(!output.contains("Increment done"), "{output}");
    assert!(read(&app, &["story", "show", "--id", "Story-0"]).contains("State: done\n"));
    // A replay writes the same output again, result line included, WFST-FR-00003.
    assert_eq!(import_ok(&app, &file), output);

    // WFST-AR-00161: no other command of the migration writes a result line.
    for args in [
        &["next"][..],
        &["revision"][..],
        &["report"][..],
        &["question", "list"][..],
        &["finding", "list"][..],
        &["task", "show", "--id", "Task-3"][..],
        &["story", "show", "--id", "Story-1"][..],
        &["answer", "find", "--item", "plan"][..],
    ] {
        let shown = read(&app, args);
        assert!(!shown.contains("Imported:"), "{args:?}: {shown}");
    }
}

#[test]
fn wfst_ar_00159_refused_import_writes_no_result_line() {
    let app = App::new("story9_recheck_refused");
    let (_, _, _, text) = unmappable().remove(0);
    let file = app.root.join("plan_import.txt");
    fs::write(&file, text).unwrap();
    let outcome = import(&app, &file, "Story9-import");
    assert_eq!(outcome.exit, 4);
    assert_eq!(outcome.stdout, "");
}

// Re-check WFST-AR-00157 and WFST-AR-00158: the coverage line of an imported plan.

#[test]
fn wfst_ar_00157_wfst_ar_00158_imported_covering_tasks_on_one_line_in_plan_order() {
    let app = App::new("story9_recheck_coverage");
    let file = write_file(&app, "plan_import.txt", &migrated_plan());
    import_ok(&app, &file);
    let shown = read(&app, &["report"]);
    assert_eq!(fs::read_to_string(app.report()).unwrap(), shown);
    let coverage: Vec<&str> = shown
        .split("\n## Requirement Coverage\n\n")
        .nth(1)
        .unwrap()
        .split("\n\n")
        .next()
        .unwrap()
        .lines()
        .collect();
    // Plan order: Inc-1 tasks in record order, then Inc-2 tasks in record order,
    // which differs from the record order and from both ID orders.
    assert_eq!(
        coverage,
        [
            "- Req-1: not implemented, not verified, covering tasks Task-3 done, \
             Task-10 in-progress, Task-9 planned, Task-11 retired",
            "- Req-2: not implemented, not verified, covering tasks none",
            "- Req-4: implemented, not verified, covering tasks Task-3 done",
        ]
    );
    // One line per approved requirement that a line-based tool finds with the ID.
    for requirement in ["Req-1", "Req-2", "Req-4"] {
        let found: Vec<&str> = shown
            .lines()
            .filter(|line| line.starts_with(&format!("- {requirement}: ")))
            .collect();
        assert_eq!(found.len(), 1, "{requirement}: {found:?}");
        assert!(found[0].contains(", covering tasks "), "{}", found[0]);
    }
    assert!(
        !shown.contains("- Req-3: "),
        "a draft requirement has no coverage"
    );
}

/// Re-check WFST-AR-00157 and WFST-AR-00158 on the `gui_editor` plan, in process and
/// read-only: the report the tool writes for the migrated state shows the covering tasks of
/// each approved requirement on its coverage line, in plan order.
#[test]
fn wfst_ar_00157_wfst_ar_00158_gui_editor_report_lists_covering_tasks() {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../gui_editor/docs");
    let plan = store::read(&fs::read_to_string(docs.join("PLAN_STATE.txt")).unwrap()).unwrap();
    let written = report::write(&plan);
    let order: Vec<String> = plan
        .tasks_in_plan_order()
        .iter()
        .map(|task| task.id.to_string())
        .collect();
    let mut lines_seen = 0;
    for requirement in plan.requirements() {
        let prefix = format!("- {}: ", requirement.id);
        let found: Vec<&str> = written.lines().filter(|l| l.starts_with(&prefix)).collect();
        if requirement.status.name() != "approved" {
            assert!(found.is_empty(), "{}", requirement.id);
            continue;
        }
        assert_eq!(found.len(), 1, "{}", requirement.id);
        lines_seen += 1;
        let listed = found[0].split_once(", covering tasks ").unwrap().1;
        let expected: Vec<String> = plan
            .tasks_in_plan_order()
            .iter()
            .filter(|task| task.covers.contains(&requirement.id))
            .map(|task| format!("{} {}", task.id, task.state))
            .collect();
        if expected.is_empty() {
            assert_eq!(listed, "none", "{}", requirement.id);
        } else {
            assert_eq!(listed, expected.join(", "), "{}", requirement.id);
            let positions: Vec<usize> = expected
                .iter()
                .map(|entry| {
                    let id = entry.split(' ').next().unwrap();
                    order.iter().position(|task| task == id).unwrap()
                })
                .collect();
            assert!(positions.windows(2).all(|pair| pair[0] < pair[1]));
        }
    }
    assert!(lines_seen > 0);
}

// Security: WFST-AR-00091, WFST-AR-00092, WFST-AR-00047 for imported text.

/// WFST-AR-00091: an import whose file is the state file of the same application,
/// which holds no record and so takes an import, must leave the import file unchanged.
/// Regression test for Defect-36: the tool accepts the import and writes the request record
/// into the import file.
#[test]
#[ignore = "Defect-36: an import from the own state file changes the import file"]
fn wfst_ar_00091_import_from_the_own_state_file_leaves_it_unchanged() {
    let app = App::new("story9_own_state_file");
    let header = "planstatemachine-state 1\n";
    fs::write(app.state(), header).unwrap();
    let outcome = import(&app, &app.state(), "Story9-import");
    assert_eq!(
        app.state_text(),
        header,
        "the import file was changed; exit {}, stdout {:?}, stderr {:?}",
        outcome.exit,
        outcome.stdout,
        outcome.stderr
    );
}

/// WFST-AR-00091: a hard link of the import file to the state file path stays unchanged.
#[test]
fn wfst_ar_00091_import_file_hard_linked_to_the_state_file_stays_unchanged() {
    let app = App::new("story9_hard_link");
    let file = write_file(&app, "plan_import.txt", &migrated_plan());
    fs::hard_link(&file, app.state()).unwrap_or_else(|error| panic!("hard link: {error}"));
    // The state file now holds records, so the import is refused, WFST-FR-00185.
    let outcome = import(&app, &file, "Story9-import");
    assert_eq!(outcome.exit, 4, "{}", outcome.stdout);
    assert_eq!(fs::read_to_string(&file).unwrap(), joined(&migrated_plan()));
}

/// WFST-AR-00092: device files are not regular files and are refused without a read,
/// so an endless device does not hang the tool.
#[test]
fn wfst_ar_00092_device_import_file_is_refused_without_blocking() {
    let app = App::new("story9_device");
    for device in ["/dev/zero", "/dev/null", "/dev/urandom"] {
        let started = Instant::now();
        let outcome = import(&app, Path::new(device), "Story9-import");
        assert!(started.elapsed() < Duration::from_secs(10), "{device}");
        assert_eq!(outcome.exit, 4, "{device}: {}", outcome.stderr);
        assert!(
            outcome.stderr.starts_with("403 Forbidden: "),
            "{device}: {}",
            outcome.stderr
        );
        assert!(outcome.stdout.is_empty());
    }
    assert_eq!(app.tree(), vec!["app", "app/docs"]);
}

/// WFST-AR-00092: an import file path that reaches a symbolic link through a `..` part
/// is refused like the link itself.
#[test]
fn wfst_ar_00092_linked_import_file_is_refused_even_through_a_relative_traversal() {
    let app = App::new("story9_link_traversal");
    let real = write_file(&app, "real.txt", &migrated_plan());
    let link = app.docs().join("plan_import.txt");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let traversal = app.docs().join("..").join("docs").join("plan_import.txt");
    let outcome = import(&app, &traversal, "Story9-import");
    assert_eq!(outcome.exit, 4, "{}", outcome.stdout);
    assert!(
        outcome.stderr.starts_with("403 Forbidden: "),
        "{}",
        outcome.stderr
    );
    assert!(!app.state().exists());
}

/// WFST-AR-00047 for imported text: Markdown, HTML, and a fake coverage line in an imported
/// answer and wait reason show as typed and add no line to the status report.
#[test]
fn wfst_ar_00047_imported_text_cannot_inject_into_the_report() {
    let app = App::new("story9_report_injection");
    let mut lines = migrated_plan();
    let hostile_answer = r"text=x\n\n## Requirement Coverage\n\n- Req-9: implemented\, verified\, covering tasks Task-9 done <script>alert(1)</script> [x](javascript:alert(1)) `y`";
    lines[18] = rec(&[
        "answer",
        "date=2025-05-06",
        "agent=planner",
        "item=plan",
        "approves=yes",
        "question=Approve the plan?",
        hostile_answer,
    ]);
    let file = write_file(&app, "plan_import.txt", &lines);
    import_ok(&app, &file);
    let shown = read(&app, &["report"]);
    let headings = shown
        .lines()
        .filter(|line| line.starts_with("## Requirement Coverage"));
    assert_eq!(headings.count(), 1, "{shown}");
    assert!(
        !shown.lines().any(|line| line.starts_with("- Req-9")),
        "{shown}"
    );
    assert!(!shown.contains("<script>"), "{shown}");
    assert!(shown.contains("&lt;script&gt;"), "{shown}");
    assert!(!shown.contains("[x](javascript"), "{shown}");
}
