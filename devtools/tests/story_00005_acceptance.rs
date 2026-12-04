//! Confirm tests of WFST-STORY-00005, questions and answers, through the command line.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`: WFST-FR-00041, WFST-FR-00122,
//! WFST-FR-00125, WFST-FR-00129, WFST-FR-00131, WFST-FR-00134, WFST-FR-00139, and
//! WFST-FR-00140, for WFST-STORY-00005-Criterion-1 to Criterion-4 in
//! `devtools/docs/USER_STORIES.md`.
//! The other requirements of the story have their tests in `answers.rs`, `persistence.rs`,
//! `command_line.rs`, and `command_binary.rs`; these tests add the cases those files miss.
//! Every refusal is checked for its exact status code with the shared `App::refused`,
//! which also checks that the refusal changed neither file.
//! All data is synthetic.

mod cli_support;

use cli_support::{App, TODAY, approved_plan};
use devtools::id::Text;
use devtools::plan::{NewQuestion, Plan};
use devtools::refusal::Refusal;

const R: &str = "--request";

fn question_add(id: &str, item: &str, options: &[&str], default: &str) -> Vec<String> {
    let mut args: Vec<String> = ["question", "add", "--id", id, "--item", item, "--text"]
        .iter()
        .map(|arg| (*arg).to_owned())
        .collect();
    args.push(format!("Synthetic question {id}?"));
    for option in options {
        args.extend(["--option".to_owned(), (*option).to_owned()]);
    }
    args.extend(["--default".to_owned(), default.to_owned()]);
    args
}

fn refused_question(app: &App, args: &[String], reason: &str) {
    let mut all: Vec<&str> = args.iter().map(String::as_str).collect();
    all.extend([R, "Probe-1", "--by", "planner"]);
    let outcome = app.refused(&all, 400);
    assert!(outcome.stderr.contains(reason), "{}", outcome.stderr);
}

fn answer_record(app: &App, item: &str, question_id: Option<&str>, question: &str, text: &str) {
    let mut args = vec![
        "answer",
        "record",
        "--item",
        item,
        "--agent",
        "architect",
        "--question",
        question,
        "--answer",
        text,
    ];
    if let Some(id) = question_id {
        args.extend(["--question-id", id]);
    }
    app.change(&args);
}

fn texts(values: &[&str]) -> Vec<Text> {
    values.iter().map(|value| value.parse().unwrap()).collect()
}

fn new_question(options: &[&str], default: &str) -> NewQuestion {
    NewQuestion {
        id: "Q-1".parse().unwrap(),
        item_key: "Task-1".parse().unwrap(),
        text: "Synthetic question?".parse().unwrap(),
        options: texts(options),
        default: default.parse().unwrap(),
    }
}

#[test]
fn wfst_fr_00139_refuses_a_new_question_without_an_option() {
    let mut plan = Plan::default();
    let before = plan.clone();
    let refusal = plan.add_question(new_question(&[], "yes")).unwrap_err();
    assert_eq!(
        refusal,
        Refusal::QuestionWithoutOptions("Q-1".parse().unwrap())
    );
    assert_eq!(plan, before);

    let app = App::new("story_00005_no_option");
    approved_plan(&app);
    refused_question(
        &app,
        &question_add("Q-1", "Task-1", &[], "yes"),
        "needs at least one option",
    );
    assert_eq!(app.ok(&["question", "list"]), "Questions: none\n");
}

/// The default compares exactly with each option, so a near miss is refused.
#[test]
fn wfst_fr_00140_refuses_a_default_that_is_not_one_of_the_options() {
    for default in ["Yes", "yes ", "ye", "no", "yes, no"] {
        let mut plan = Plan::default();
        let before = plan.clone();
        let refusal = plan
            .add_question(new_question(&["yes", "later"], default))
            .unwrap_err();
        assert_eq!(
            refusal,
            Refusal::DefaultNotAnOption("Q-1".parse().unwrap()),
            "{default:?}"
        );
        assert_eq!(plan, before, "{default:?}");
    }

    let app = App::new("story_00005_default");
    approved_plan(&app);
    for default in ["Yes", "ye", "no"] {
        refused_question(
            &app,
            &question_add("Q-1", "Task-1", &["yes", "later"], default),
            "is not one of its options",
        );
    }
    // The default may be any of the options, not only the first.
    let accepted: Vec<String> = question_add("Q-1", "Task-1", &["yes", "later"], "later");
    app.change(&accepted.iter().map(String::as_str).collect::<Vec<_>>());
}

/// WFST-STORY-00005-Criterion-1 to Criterion-4 end to end, through the command line:
/// a pending question lists its options and default, the answer to it removes it,
/// the answer keeps every field, and `answer find` returns every answer for the item.
#[test]
fn wfst_fr_00041_wfst_fr_00122_wfst_fr_00125_wfst_fr_00134_questions_and_answers_end_to_end() {
    let app = App::new("story_00005_end_to_end");
    approved_plan(&app);
    let add = |args: Vec<String>| app.change(&args.iter().map(String::as_str).collect::<Vec<_>>());
    add(question_add("Q-1", "Task-1", &["split", "keep"], "keep"));
    add(question_add("Q-2", "Task-1", &["now", "later"], "later"));
    add(question_add("Q-3", "Story-1", &["yes"], "yes"));

    // Criterion-4: every pending question lists its options and its proposed default.
    let pending = "Question: Q-1\titem: Task-1\ttext: Synthetic question Q-1?\toption: split\t\
                   option: keep\tdefault: keep\n\
                   Question: Q-2\titem: Task-1\ttext: Synthetic question Q-2?\toption: now\t\
                   option: later\tdefault: later\n\
                   Question: Q-3\titem: Story-1\ttext: Synthetic question Q-3?\toption: yes\t\
                   default: yes\n";
    assert_eq!(app.ok(&["question", "list"]), pending);
    assert_eq!(
        app.ok(&["next"]),
        format!("Ask product owner: pending questions\n{pending}")
    );

    // Criterion-3: the answer to Q-2 removes Q-2 only.
    answer_record(
        &app,
        "Task-1",
        Some("Q-2"),
        "Synthetic question Q-2?",
        "Later.",
    );
    let listed = app.ok(&["question", "list"]);
    assert!(!listed.contains("Q-2"), "{listed}");
    assert!(listed.contains("Question: Q-1\t") && listed.contains("Question: Q-3\t"));
    // An answer without a question ID settles the item but removes no question.
    answer_record(&app, "Task-1", None, "Keep the task?", "Keep it.");
    assert_eq!(app.ok(&["question", "list"]), listed);
    answer_record(&app, "Story-10", None, "Other story?", "No.");

    // Criterion-1 and Criterion-2: every answer for Task-1, in recorded order, with its
    // date, asking agent, item, question, and answer text; nothing for a near-miss key.
    assert_eq!(
        app.ok(&["answer", "find", "--item", "Task-1"]),
        format!(
            "Answer: {TODAY}\tagent: architect\tquestion-id: Q-2\t\
             question: Synthetic question Q-2?\ttext: Later.\n\
             Answer: {TODAY}\tagent: architect\tquestion: Keep the task?\ttext: Keep it.\n"
        )
    );
    assert_eq!(
        app.ok(&["answer", "find", "--item", "Task-10"]),
        "Answers: none\n"
    );
    let task_answers: Vec<_> = app
        .plan()
        .answers()
        .iter()
        .filter(|answer| answer.item_key.as_str() == "Task-1")
        .map(|answer| {
            (
                answer.date.as_str().to_owned(),
                answer.agent.as_str().to_owned(),
                answer.item_key.as_str().to_owned(),
                answer.question.as_str().to_owned(),
                answer.answer.as_str().to_owned(),
            )
        })
        .collect();
    let row = |question: &str, text: &str| {
        (
            TODAY.to_owned(),
            "architect".to_owned(),
            "Task-1".to_owned(),
            question.to_owned(),
            text.to_owned(),
        )
    };
    assert_eq!(
        task_answers,
        [
            row("Synthetic question Q-2?", "Later."),
            row("Keep the task?", "Keep it.")
        ]
    );
}

/// The plan approval stays through accepted and refused later commands,
/// including a later answer about the plan without the approval marker.
#[test]
fn wfst_fr_00129_plan_approval_survives_later_commands_through_the_command_line() {
    let app = App::new("story_00005_approval");
    approved_plan(&app);
    let check = |step: &str| {
        assert!(app.plan().is_approved(), "approval lost after {step}");
        let next = app.ok(&["next"]);
        assert!(
            !next.starts_with("Ask product owner: plan approval"),
            "{step}: {next}"
        );
    };
    check("setup");
    let plan_question = question_add("Q-1", "plan", &["approve", "reject"], "approve");
    app.change(&plan_question.iter().map(String::as_str).collect::<Vec<_>>());
    check("question about the plan");
    answer_record(&app, "plan", Some("Q-1"), "Approve the plan?", "reject");
    check("rejection of the plan");
    let steps: [(&str, &[&str]); 6] = [
        (
            "story",
            &["story", "add", "--id", "Story-2", "--increment", "Inc-2"],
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
        ("defer", &["story", "defer", "--id", "Story-2"]),
        ("retire", &["story", "retire", "--id", "Story-2"]),
    ];
    for (step, args) in steps {
        app.change(args);
        check(step);
    }
    app.refused(
        &[
            "answer",
            "record",
            "--item",
            "Story-1",
            "--agent",
            "orchestrator",
            "--question",
            "Approve?",
            "--answer",
            "Yes.",
            "--approves-plan",
            R,
            "Probe-1",
            "--by",
            "planner",
        ],
        400,
    );
    check("refused approval marker");
}
