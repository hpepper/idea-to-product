//! Story acceptance tests of WFST-STORY-00005, questions and answers, by the tester.
//!
//! Every command runs through the real `planstatemachine` binary, one process per command,
//! so the tests cross Task-8 and Task-9 the way agents use the tool.
//! Requirements, in `devtools/docs/REQUIREMENTS.md`: WFST-AR-00037, WFST-FR-00041,
//! WFST-FR-00120 to WFST-FR-00129, WFST-FR-00131, WFST-FR-00134, WFST-FR-00139,
//! WFST-FR-00140, and WFST-FR-00203, for WFST-STORY-00005-Criterion-1 to Criterion-5 in
//! `devtools/docs/USER_STORIES.md`.
//! Each test name starts with the story or requirement ID it verifies.
//! All data is synthetic.

mod cli_support;

use std::cell::Cell;
use std::ffi::OsString;
use std::fs;
use std::process::{Command, Output};

use cli_support::App;
use devtools::store;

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
        let output: Output = Command::new(env!("CARGO_BIN_EXE_planstatemachine"))
            .args(&all)
            .output()
            .unwrap();
        Run {
            exit: output.status.code().unwrap_or(-1),
            stdout: String::from_utf8(output.stdout).unwrap(),
            stderr: String::from_utf8(output.stderr).unwrap(),
        }
    }

    /// A read-only command that must be accepted.
    fn read(&self, args: &[&str]) -> String {
        let run = self.run(args);
        assert_eq!(run.exit, 0, "{args:?}: {}", run.stderr);
        assert!(run.stderr.is_empty(), "{args:?}: {}", run.stderr);
        run.stdout
    }

    /// A state-changing command by the given caller with a fresh request ID.
    fn change_by(&self, caller: &str, args: &[&str]) -> String {
        let request = self.next_request();
        let mut all = args.to_vec();
        all.extend(["--request", request.as_str(), "--by", caller]);
        let run = self.run(&all);
        assert_eq!(run.exit, 0, "{all:?}: {}", run.stderr);
        assert!(run.stderr.is_empty(), "{all:?}: {}", run.stderr);
        run.stdout
    }

    fn change(&self, args: &[&str]) -> String {
        self.change_by("planner", args)
    }

    fn next_request(&self) -> String {
        let next = self.requests.get() + 1;
        self.requests.set(next);
        format!("Story5-{next}")
    }

    /// A state-changing command that must be refused with exit status 4 and the exact
    /// status code, and that leaves the state file and the status report byte for byte.
    fn refused(&self, args: &[&str], status: &str) -> String {
        let state = fs::read(self.app.state()).ok();
        let report = fs::read(self.app.report()).ok();
        let mut all = args.to_vec();
        all.extend(["--request", "Story5-probe", "--by", "planner"]);
        let run = self.run(&all);
        assert_eq!(run.exit, 4, "{all:?}: {}", run.stderr);
        assert!(run.stdout.is_empty(), "{all:?}: {}", run.stdout);
        assert!(
            run.stderr.starts_with(&format!("{status}: ")),
            "{all:?}: expected {status}, got {}",
            run.stderr
        );
        assert_eq!(fs::read(self.app.state()).ok(), state, "{all:?}");
        assert_eq!(fs::read(self.app.report()).ok(), report, "{all:?}");
        run.stderr
    }

    fn state_text(&self) -> String {
        fs::read_to_string(self.app.state()).unwrap()
    }

    fn answer_records(&self) -> Vec<String> {
        self.state_text()
            .lines()
            .filter(|line| line.starts_with("answer\t"))
            .map(str::to_owned)
            .collect()
    }

    fn approved(&self) -> bool {
        store::read(&self.state_text()).unwrap().is_approved()
    }
}

fn utc_today() -> String {
    let output = Command::new("date").args(["-u", "+%F"]).output().unwrap();
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

/// Req-1 approved, Story-1 in Inc-1, and Task-1, without the plan approval.
fn base_plan(session: &Session) {
    session.change_by(
        "architect",
        &["req", "status", "--id", "Req-1", "--status", "draft"],
    );
    session.change_by(
        "architect",
        &["req", "status", "--id", "Req-1", "--status", "approved"],
    );
    session.change(&["story", "add", "--id", "Story-1", "--increment", "Inc-1"]);
    session.change(&[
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
    ]);
}

fn question_args<'a>(
    id: &'a str,
    item: &'a str,
    text: &'a str,
    options: &[&'a str],
    default: &'a str,
) -> Vec<&'a str> {
    let mut args = vec![
        "question", "add", "--id", id, "--item", item, "--text", text,
    ];
    for option in options {
        args.extend(["--option", option]);
    }
    args.extend(["--default", default]);
    args
}

fn answer_args<'a>(
    item: &'a str,
    question_id: Option<&'a str>,
    question: &'a str,
    text: &'a str,
) -> Vec<&'a str> {
    let mut args = vec![
        "answer",
        "record",
        "--item",
        item,
        "--agent",
        "orchestrator",
        "--question",
        question,
        "--answer",
        text,
    ];
    if let Some(id) = question_id {
        args.extend(["--question-id", id]);
    }
    args
}

/// WFST-STORY-00005-Criterion-1 to Criterion-4, with WFST-AR-00037, WFST-FR-00041,
/// WFST-FR-00120, WFST-FR-00122, WFST-FR-00125, WFST-FR-00126, WFST-FR-00131, and
/// WFST-FR-00134: the flow an agent session runs, one process per command.
#[test]
fn wfst_story_00005_criteria_1_to_4_question_to_answer_flow_through_the_binary() {
    let session = Session::new("story5_accept_flow");
    base_plan(&session);
    assert!(
        session
            .read(&["next"])
            .starts_with("Ask product owner: plan approval\n")
    );
    assert_eq!(session.read(&["question", "list"]), "Questions: none\n");

    session.change(&question_args(
        "Q-1",
        "plan",
        "Approve the plan?",
        &["approve", "reject"],
        "approve",
    ));
    session.change(&question_args(
        "Q-2",
        "Task-1",
        "Split Task-1?",
        &["split", "keep", "drop"],
        "keep",
    ));
    session.change(&question_args(
        "Q-3",
        "Story-1",
        "Keep Story-1 in Inc-1?",
        &["yes"],
        "yes",
    ));

    // Criterion-4 and WFST-FR-00134: one line per pending question, every option, the default.
    assert_eq!(
        session.read(&["question", "list"]),
        "Question: Q-1\titem: plan\ttext: Approve the plan?\toption: approve\toption: reject\t\
         default: approve\n\
         Question: Q-2\titem: Task-1\ttext: Split Task-1?\toption: split\toption: keep\t\
         option: drop\tdefault: keep\n\
         Question: Q-3\titem: Story-1\ttext: Keep Story-1 in Inc-1?\toption: yes\tdefault: yes\n"
    );
    // WFST-FR-00120: the pending questions survive into a new process from the state file.
    let plan = store::read(&session.state_text()).unwrap();
    let stored: Vec<_> = plan
        .questions()
        .iter()
        .map(|question| {
            (
                question.id.as_str().to_owned(),
                question.item_key.as_str().to_owned(),
                question.text.as_str().to_owned(),
                question
                    .options
                    .iter()
                    .map(|option| option.as_str().to_owned())
                    .collect::<Vec<_>>(),
                question.default.as_str().to_owned(),
            )
        })
        .collect();
    assert_eq!(stored[1].0, "Q-2");
    assert_eq!(stored[1].1, "Task-1");
    assert_eq!(stored[1].2, "Split Task-1?");
    assert_eq!(stored[1].3, ["split", "keep", "drop"]);
    assert_eq!(stored[1].4, "keep");

    // WFST-FR-00126 and Criterion-3: the answer to Q-1 approves the plan and removes Q-1.
    let day_before = utc_today();
    let mut approve = answer_args("plan", Some("Q-1"), "Approve the plan?", "approve");
    approve.push("--approves-plan");
    session.change_by("orchestrator", &approve);
    assert!(session.approved());
    let next = session.read(&["next"]);
    assert!(
        next.starts_with("Ask product owner: pending questions\n"),
        "{next}"
    );
    assert!(!next.contains("Q-1"), "{next}");

    // WFST-AR-00037 and WFST-FR-00125: a multi-line answer with a backslash stays verbatim.
    let verbatim = "Keep Task-1.\nSplit it later if it grows.\\n stays two characters.";
    session.change_by(
        "orchestrator",
        &answer_args("Task-1", Some("Q-2"), "Split Task-1?", verbatim),
    );
    session.change_by(
        "orchestrator",
        &answer_args("Task-1", None, "Who owns Task-1?", "The developer."),
    );
    let day_after = utc_today();

    // Criterion-3 and WFST-FR-00122: only the answered questions are gone.
    assert_eq!(
        session.read(&["question", "list"]),
        "Question: Q-3\titem: Story-1\ttext: Keep Story-1 in Inc-1?\toption: yes\tdefault: yes\n"
    );

    // Criterion-1, Criterion-2, WFST-FR-00041, and WFST-FR-00131: every answer for the key,
    // in recorded order, with its UTC date, agent, question ID, question, and text.
    let found = session.read(&["answer", "find", "--item", "Task-1"]);
    let lines: Vec<&str> = found.lines().collect();
    assert_eq!(lines.len(), 2, "{found}");
    // The two answers are recorded in separate processes, so a run across UTC midnight
    // gives each line its own date; each date is checked on its own.
    let dates: Vec<&str> = lines
        .iter()
        .map(|line| {
            line.strip_prefix("Answer: ")
                .and_then(|rest| rest.split('\t').next())
                .unwrap()
        })
        .collect();
    for date in &dates {
        assert!(*date == day_before || *date == day_after, "{date}");
    }
    assert!(dates[0] <= dates[1], "{dates:?}");
    let (first_date, second_date) = (dates[0], dates[1]);
    assert_eq!(
        found,
        format!(
            "Answer: {first_date}\tagent: orchestrator\tquestion-id: Q-2\t\
             question: Split Task-1?\t\
             text: Keep Task-1.\\nSplit it later if it grows.\\\\n stays two characters.\n\
             Answer: {second_date}\tagent: orchestrator\tquestion: Who owns Task-1?\t\
             text: The developer.\n"
        )
    );
    let date = first_date;
    assert_eq!(
        session.read(&["answer", "find", "--item", "Story-1"]),
        "Answers: none\n"
    );
    assert_eq!(
        session.read(&["answer", "find", "--item", "Task-10"]),
        "Answers: none\n"
    );
    assert_eq!(
        session
            .read(&["answer", "find", "--item", "plan"])
            .lines()
            .count(),
        1
    );

    // Criterion-1: the stored answer keeps the item key and the exact text, line feed included.
    let plan = store::read(&session.state_text()).unwrap();
    let answer = &plan.answers()[1];
    assert_eq!(answer.item_key.as_str(), "Task-1");
    assert_eq!(answer.question_id.as_ref().unwrap().as_str(), "Q-2");
    assert_eq!(answer.agent.as_str(), "orchestrator");
    assert_eq!(answer.question.as_str(), "Split Task-1?");
    assert_eq!(answer.answer.as_str(), verbatim);
    assert_eq!(answer.date.as_str(), date);
}

/// WFST-STORY-00005-Criterion-5, WFST-FR-00203, and WFST-FR-00129: answers recorded in one
/// session stay byte for byte through a later session of accepted, replayed, and refused
/// commands of every kind, and `answer find` keeps returning them.
#[test]
fn wfst_story_00005_criterion_5_answers_survive_a_later_session() {
    let session = Session::new("story5_accept_audit");
    base_plan(&session);
    session.change(&question_args(
        "Q-1",
        "Story-1",
        "Keep Story-1?",
        &["yes", "no"],
        "yes",
    ));
    let mut approve = answer_args("plan", None, "Approve the plan?", "Yes.\nGo ahead.");
    approve.push("--approves-plan");
    session.change_by("orchestrator", &approve);
    let first_request = session.requests.get();
    session.change_by(
        "orchestrator",
        &answer_args("Story-1", Some("Q-1"), "Keep Story-1?", "yes"),
    );
    session.change_by(
        "orchestrator",
        &answer_args("Task-1", None, "Scope of Task-1?", "Only the parser."),
    );

    let records = session.answer_records();
    assert_eq!(records.len(), 3);
    let finds: Vec<String> = ["plan", "Story-1", "Task-1"]
        .iter()
        .map(|item| session.read(&["answer", "find", "--item", item]))
        .collect();
    let check = |step: &str, added: usize| {
        let now = session.answer_records();
        assert!(now.starts_with(&records), "{step}: {now:#?}");
        assert_eq!(now.len(), records.len() + added, "{step}: {now:#?}");
        for (item, before) in ["plan", "Story-1", "Task-1"].iter().zip(&finds) {
            let after = session.read(&["answer", "find", "--item", item]);
            assert!(
                after.starts_with(before.as_str()),
                "{step}: {item}: {after}"
            );
        }
        assert!(session.approved(), "{step}: plan approval lost");
        assert!(
            !session
                .read(&["next"])
                .starts_with("Ask product owner: plan approval"),
            "{step}"
        );
    };

    // A replay of the plan approval with its first request ID adds nothing.
    let mut replay = approve.clone();
    let first = format!("Story5-{first_request}");
    replay.extend(["--request", first.as_str(), "--by", "orchestrator"]);
    let run = session.run(&replay);
    assert_eq!(run.exit, 0, "{}", run.stderr);
    check("replay", 0);

    // Refused attempts to overwrite or reuse answered questions change nothing.
    session.refused(
        &answer_args("Story-1", Some("Q-1"), "Keep Story-1?", "no"),
        "404 Not Found",
    );
    session.refused(
        &question_args("Q-1", "Story-1", "Keep Story-1?", &["no"], "no"),
        "409 Conflict",
    );
    check("refusals", 0);

    let steps: [(&str, &[&str]); 12] = [
        (
            "story add",
            &["story", "add", "--id", "Story-2", "--increment", "Inc-2"],
        ),
        (
            "task update",
            &[
                "task",
                "update",
                "--id",
                "Task-1",
                "--changed-file",
                "src/parser.rs",
                "--summary",
                "Parser only.",
            ],
        ),
        (
            "in progress",
            &["task", "state", "--id", "Task-1", "--to", "in-progress"],
        ),
        (
            "verified",
            &["task", "state", "--id", "Task-1", "--to", "verified"],
        ),
        ("done", &["task", "state", "--id", "Task-1", "--to", "done"]),
        (
            "acceptance",
            &[
                "acceptance",
                "record",
                "--story",
                "Story-1",
                "--result",
                "passed",
            ],
        ),
        (
            "reopen",
            &["story", "reopen", "--id", "Story-1", "--recheck", "Req-1"],
        ),
        (
            "finding",
            &[
                "finding",
                "record",
                "--agent",
                "tester",
                "--item",
                "Task-1",
                "--location",
                "src/cli.rs, fn run",
                "--text",
                "Synthetic finding.",
            ],
        ),
        (
            "question",
            &[
                "question",
                "add",
                "--id",
                "Q-2",
                "--item",
                "Task-1",
                "--text",
                "More?",
                "--option",
                "no",
                "--default",
                "no",
            ],
        ),
        ("defer", &["story", "defer", "--id", "Story-2"]),
        ("retire", &["story", "retire", "--id", "Story-2"]),
        (
            "req draft",
            &["req", "status", "--id", "Req-2", "--status", "draft"],
        ),
    ];
    for (step, args) in steps {
        session.change(args);
        check(step, 0);
    }

    // A later answer is appended after the earlier ones and changes none of them.
    session.change_by(
        "orchestrator",
        &answer_args("Task-1", Some("Q-2"), "More?", "no"),
    );
    check("later answer", 1);
    // An answer about the plan without the marker keeps the approval.
    session.change_by(
        "orchestrator",
        &answer_args("plan", None, "Revisit the plan?", "reject"),
    );
    check("plan answer without marker", 2);
}

/// WFST-FR-00121, WFST-FR-00123, WFST-FR-00124, WFST-FR-00127, WFST-FR-00128,
/// WFST-FR-00139, and WFST-FR-00140 through the binary: exit status 4, the exact status
/// code, and no change to either file.
#[test]
fn wfst_story_00005_question_and_answer_refusals_through_the_binary() {
    let session = Session::new("story5_accept_refusals");
    base_plan(&session);
    session.change(&question_args("Q-1", "Task-1", "Which?", &["a", "b"], "a"));

    // WFST-FR-00139: no `--option` flag at all; the rule names the missing option.
    let stderr = session.refused(
        &[
            "question",
            "add",
            "--id",
            "Q-2",
            "--item",
            "Task-1",
            "--text",
            "Which?",
            "--default",
            "a",
        ],
        "400 Bad Request",
    );
    assert!(stderr.contains("option"), "{stderr}");
    // WFST-FR-00140: default outside the options, case and padding near misses included.
    for default in ["c", "A", "a ", "a, b"] {
        let stderr = session.refused(
            &question_args("Q-2", "Task-1", "Which?", &["a", "b"], default),
            "400 Bad Request",
        );
        assert!(stderr.contains("option"), "{stderr}");
    }
    // WFST-FR-00121: the ID of a pending question, then the ID of an answered one.
    session.refused(
        &question_args("Q-1", "Story-1", "Other?", &["a"], "a"),
        "409 Conflict",
    );
    session.change_by(
        "orchestrator",
        &answer_args("Task-1", Some("Q-1"), "Which?", "b"),
    );
    session.refused(
        &question_args("Q-1", "Task-1", "Again?", &["a"], "a"),
        "409 Conflict",
    );
    // WFST-FR-00123: an answer that names an unknown or an already answered question.
    session.refused(
        &answer_args("Task-1", Some("Q-9"), "Which?", "a"),
        "404 Not Found",
    );
    session.refused(
        &answer_args("Task-1", Some("Q-1"), "Which?", "a"),
        "404 Not Found",
    );
    // WFST-FR-00124: an answer whose item key differs from its question's.
    session.change(&question_args("Q-3", "Task-1", "Which?", &["a"], "a"));
    for other in ["Story-1", "plan", "Task-10", "task-1"] {
        session.refused(
            &answer_args(other, Some("Q-3"), "Which?", "a"),
            "409 Conflict",
        );
    }
    // WFST-FR-00127: the approval marker on any key other than `plan`.
    for key in ["Task-1", "Story-1", "Req-1", "Plan"] {
        let mut args = answer_args(key, None, "Approve?", "Yes.");
        args.push("--approves-plan");
        session.refused(&args, "400 Bad Request");
    }
    assert!(!session.approved());
    // WFST-FR-00128: `plan` as a story, task, or requirement ID.
    session.refused(
        &["story", "add", "--id", "plan", "--increment", "Inc-1"],
        "400 Bad Request",
    );
    session.refused(
        &[
            "task",
            "add",
            "--id",
            "plan",
            "--story",
            "Story-1",
            "--kind",
            "story",
            "--increment",
            "Inc-1",
        ],
        "400 Bad Request",
    );
    session.refused(
        &["req", "status", "--id", "plan", "--status", "draft"],
        "400 Bad Request",
    );
    assert_eq!(
        session.read(&["question", "list"]),
        "Question: Q-3\titem: Task-1\ttext: Which?\toption: a\tdefault: a\n"
    );
    assert_eq!(session.answer_records().len(), 1);
}

/// Security for WFST-FR-00041 and WFST-FR-00125: answer text cannot forge an output line or a
/// state record, hostile text is stored verbatim without being run, and a hostile item key
/// for `answer find` is refused without touching the state.
#[test]
fn wfst_story_00005_security_answer_text_cannot_forge_answers_or_run() {
    let session = Session::new("story5_accept_security");
    base_plan(&session);
    let marker = session.app.root.join("pwned");
    let hostile = format!(
        "ok\nAnswer: 1999-01-01\tagent: forged\nanswer\tforged\n$(touch {m}) `touch {m}` \
         <script>alert(1)</script> ' OR '1'='1",
        m = marker.display()
    );
    // A tab is a Cc character, so WFST-AR-00034 refuses it; the line feeds are allowed.
    session.refused(
        &answer_args("Task-1", None, "Forge?", &hostile),
        "400 Bad Request",
    );
    let hostile = hostile.replace('\t', " ");
    session.change_by(
        "orchestrator",
        &answer_args("Task-1", None, "Forge?", &hostile),
    );
    // `Command` starts no shell, so the marker guards against a future shell-out only.
    assert!(!marker.exists(), "answer text was run by a shell");
    let found = session.read(&["answer", "find", "--item", "Task-1"]);
    assert_eq!(found.lines().count(), 1, "{found}");
    // Any separator counts, so a forged line that starts with `answer` would show here.
    let raw_answer_lines = session
        .state_text()
        .lines()
        .filter(|line| line.starts_with("answer"))
        .count();
    assert_eq!(raw_answer_lines, 1, "{}", session.state_text());
    let plan = store::read(&session.state_text()).unwrap();
    assert_eq!(plan.answers()[0].answer.as_str(), hostile);
    assert!(
        session
            .read(&["answer", "find", "--item", "forged"])
            .starts_with("Answers: none")
    );

    for key in ["../../etc/passwd", "Task-1;id", "$(id)", "<b>", ""] {
        let state = session.state_text();
        let run = session.run(&["answer", "find", "--item", key]);
        assert_eq!(run.exit, 4, "{key:?}: {}", run.stdout);
        assert!(
            run.stderr.starts_with("400 Bad Request: "),
            "{key:?}: {}",
            run.stderr
        );
        assert!(run.stdout.is_empty());
        assert_eq!(session.state_text(), state);
    }
}

/// Re-check of WFST-AR-00159 for the commands of WFST-STORY-00005: `question add` and
/// `answer record` write no result line (WFST-AR-00161), zero gate lines, and then the
/// next work answer alone; `question list` and `answer find` write the requested data alone.
#[test]
fn wfst_ar_00159_story_00005_commands_write_result_gates_then_signal_or_data() {
    let session = Session::new("story5_accept_ar159");
    base_plan(&session);
    let signals = [
        "Ask product owner: ",
        "Story acceptance: ",
        "Hand off to developer: ",
        "Hand off to tester: ",
        "Plan waiting",
        "Plan complete",
    ];
    // The whole output of an accepted change must equal the next work answer read right
    // after it: no result line, no gate line, one next-step signal and its detail lines.
    let change_is_signal_only = |step: &str, caller: &str, args: &[&str]| {
        let output = session.change_by(caller, args);
        assert_eq!(output, session.read(&["next"]), "{step}");
        let first = output.lines().next().unwrap_or_default();
        assert!(
            signals.iter().any(|signal| first.starts_with(signal)),
            "{step}: {output}"
        );
        assert!(
            !output.contains("Story done:") && !output.contains("Increment done:"),
            "{step}: {output}"
        );
    };

    change_is_signal_only(
        "question add",
        "planner",
        &question_args("Q-1", "plan", "Approve?", &["approve", "reject"], "approve"),
    );
    let mut approve = answer_args("plan", Some("Q-1"), "Approve?", "approve");
    approve.push("--approves-plan");
    change_is_signal_only("answer record approves plan", "orchestrator", &approve);

    // Story-1 done: the gate line belongs to the command that finished the story only.
    for to in ["in-progress", "verified", "done"] {
        session.change(&["task", "state", "--id", "Task-1", "--to", to]);
    }
    let accepted = session.change(&[
        "acceptance",
        "record",
        "--story",
        "Story-1",
        "--result",
        "passed",
    ]);
    assert!(
        accepted.starts_with("Story done: Story-1\nIncrement done: Inc-1\n"),
        "{accepted}"
    );
    change_is_signal_only(
        "question add after done",
        "planner",
        &question_args("Q-2", "Story-1", "Keep?", &["yes"], "yes"),
    );
    change_is_signal_only(
        "answer record with question",
        "orchestrator",
        &answer_args("Story-1", Some("Q-2"), "Keep?", "yes"),
    );
    change_is_signal_only(
        "answer record without question",
        "orchestrator",
        &answer_args("Story-1", None, "Done?", "Yes.\nAnswer: forged"),
    );

    // A replay with the first request ID writes the first output again, byte for byte.
    let request = session.next_request();
    let mut first = answer_args("Task-1", None, "Replay?", "once");
    first.extend(["--request", request.as_str(), "--by", "orchestrator"]);
    let run_one = session.run(&first);
    let run_two = session.run(&first);
    assert_eq!((run_one.exit, run_two.exit), (0, 0), "{}", run_two.stderr);
    assert_eq!(run_one.stdout, run_two.stdout);
    assert_eq!(run_one.stdout, session.read(&["next"]));

    // Read commands: the requested data only, no signal and no gate line.
    let listed = session.read(&["question", "list"]);
    assert_eq!(listed, "Questions: none\n");
    session.change(&question_args("Q-3", "Task-1", "Which?", &["a", "b"], "a"));
    let listed = session.read(&["question", "list"]);
    assert_eq!(
        listed,
        "Question: Q-3\titem: Task-1\ttext: Which?\toption: a\toption: b\tdefault: a\n"
    );
    let found = session.read(&["answer", "find", "--item", "Story-1"]);
    assert_eq!(found.lines().count(), 2, "{found}");
    assert!(
        found.lines().all(|line| line.starts_with("Answer: ")),
        "{found}"
    );
    assert_eq!(
        session.read(&["answer", "find", "--item", "Req-1"]),
        "Answers: none\n"
    );
}
