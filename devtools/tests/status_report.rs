//! Status report text, through the public API.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`:
//! WFST-AR-00015, WFST-AR-00025, WFST-AR-00038, WFST-AR-00047, and WFST-AR-00085.
//! Design: DD-002 in `devtools/docs/DESIGN.md`.
//! Each test name starts with the requirement ID it verifies.
//! The tests need no files; WFST-AR-00014 is tested with files in `tests/persistence.rs`.
//! All data is synthetic.

use std::fmt::Debug;
use std::str::FromStr;

use devtools::model::{AcceptanceResult, Answer, RequirementStatus, TaskKind, TaskState};
use devtools::plan::{NewQuestion, NewStory, NewTask, Plan};
use devtools::report::{self, GENERATED_LINE, describe_next_work};

fn id<T: FromStr>(value: &str) -> T
where
    T::Err: Debug,
{
    value.parse().unwrap()
}

fn add_story(plan: &mut Plan, story: &str, increment: &str) {
    plan.add_story(NewStory {
        id: id(story),
        increment: id(increment),
        depends_on: Vec::new(),
    })
    .unwrap();
}

fn add_task(plan: &mut Plan, task: &str, story: &str, increment: &str, depends_on: &[&str]) {
    let covers = if story == "Story-1" {
        vec![id("Req-1")]
    } else {
        Vec::new()
    };
    plan.add_task(NewTask {
        id: id(task),
        story: id(story),
        kind: TaskKind::Story,
        increment: id(increment),
        depends_on: depends_on.iter().map(|value| id(value)).collect(),
        definition_of_done: vec![id("Criterion-1")],
        covers,
    })
    .unwrap();
}

fn answer(item_key: &str, question_id: Option<&str>, approves: bool, text: &str) -> Answer {
    Answer {
        date: id("2026-11-29"),
        agent: id("orchestrator"),
        question: id(&format!("Question about {item_key}?")),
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
        options: vec![id("yes"), id("no")],
        default: id("yes"),
    })
    .unwrap();
}

fn change(plan: &mut Plan, task: &str, to: TaskState, reason: Option<&str>) {
    plan.change_task_state(&id(task), to, reason.map(id))
        .unwrap();
}

/// A plan whose plan order differs from the order the items were added:
/// increments are named Inc-2 first, requirements are added out of ID order,
/// and questions are added out of ID order.
fn ordered_plan() -> Plan {
    let mut plan = Plan::default();
    for requirement in ["Req-3", "Req-1", "Req-2"] {
        plan.set_requirement_status(id(requirement), RequirementStatus::Draft, None)
            .unwrap();
        plan.set_requirement_status(id(requirement), RequirementStatus::Approved, None)
            .unwrap();
    }
    plan.set_requirement_status(id("Req-5"), RequirementStatus::Draft, None)
        .unwrap();
    plan.set_requirement_status(id("Req-4"), RequirementStatus::Draft, None)
        .unwrap();
    plan.set_requirement_status(id("Req-4"), RequirementStatus::Approved, None)
        .unwrap();
    plan.set_requirement_status(
        id("Req-4"),
        RequirementStatus::Superseded,
        Some(id("Req-3")),
    )
    .unwrap();
    add_story(&mut plan, "Story-1", "Inc-2");
    add_story(&mut plan, "Story-2", "Inc-1");
    add_story(&mut plan, "Story-3", "Inc-2");
    add_task(&mut plan, "Task-1", "Story-1", "Inc-2", &[]);
    add_task(&mut plan, "Task-2", "Story-2", "Inc-1", &["Task-1"]);
    add_task(&mut plan, "Task-3", "Story-3", "Inc-2", &[]);
    plan.record_answer(answer("plan", None, true, "Approved."))
        .unwrap();
    change(&mut plan, "Task-1", TaskState::InProgress, None);
    change(&mut plan, "Task-1", TaskState::Verified, None);
    change(&mut plan, "Task-1", TaskState::Done, None);
    plan.record_acceptance(&id("Story-1"), AcceptanceResult::Passed, Vec::new())
        .unwrap();
    change(
        &mut plan,
        "Task-3",
        TaskState::Waiting,
        Some("Waits for the product owner"),
    );
    ask(&mut plan, "Q-9", "Task-3");
    plan.record_answer(answer("Task-3", Some("Q-9"), false, "Wait."))
        .unwrap();
    ask(&mut plan, "Q-2", "Task-3");
    ask(&mut plan, "Q-1", "Story-2");
    plan
}

/// The item lines of one report section, without blank lines.
fn section<'a>(report: &'a str, heading: &str) -> Vec<&'a str> {
    let title = format!("## {heading}");
    let mut lines = report.lines().skip_while(|line| *line != title);
    assert_eq!(lines.next(), Some(title.as_str()), "no section {heading}");
    lines
        .take_while(|line| !line.starts_with("## "))
        .filter(|line| !line.is_empty())
        .collect()
}

fn position(report: &str, needle: &str) -> usize {
    report
        .find(needle)
        .unwrap_or_else(|| panic!("report lacks '{needle}':\n{report}"))
}

// WFST-AR-00015: generated-file line.

#[test]
fn wfst_ar_00015_report_states_it_is_generated_and_not_edited_by_hand() {
    for plan in [Plan::default(), ordered_plan()] {
        let text = report::write(&plan);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines[0], "# Plan Status");
        assert_eq!(lines[2], GENERATED_LINE);
        assert!(GENERATED_LINE.contains("Generated by planstatemachine"));
        assert!(GENERATED_LINE.contains("Do not edit this file by hand"));
    }
}

// WFST-AR-00085: report content and order.

#[test]
fn wfst_ar_00085_parts_follow_the_required_order() {
    let text = report::write(&ordered_plan());
    let parts = [
        GENERATED_LINE,
        "## Next Work",
        "## Pending Questions",
        "## Increments",
        "## Stories",
        "## Tasks",
        "## Requirement Coverage",
        "## Answers",
        "## Security Findings",
    ];
    let positions: Vec<usize> = parts.iter().map(|part| position(&text, part)).collect();
    assert!(
        positions.windows(2).all(|pair| pair[0] < pair[1]),
        "parts out of order: {positions:?}"
    );
    assert!(text.ends_with('\n'));
}

#[test]
fn wfst_ar_00085_next_work_is_the_answer_of_the_plan() {
    let plan = ordered_plan();
    let text = report::write(&plan);
    let next = describe_next_work(&plan.next_work());
    assert_eq!(section(&text, "Next Work"), [format!("- {next}").as_str()]);
    assert!(next.starts_with("Ask product owner"), "{next}");
    assert!(next.contains("Q-2, Q-1"), "{next}");

    let mut plan = Plan::default();
    let text = report::write(&plan);
    assert!(section(&text, "Next Work")[0].contains("item plan"));
    add_story(&mut plan, "Story-1", "Inc-1");
    plan.record_answer(answer("plan", None, true, "Approved."))
        .unwrap();
    plan.set_requirement_status(id("Req-1"), RequirementStatus::Draft, None)
        .unwrap();
    plan.set_requirement_status(id("Req-1"), RequirementStatus::Approved, None)
        .unwrap();
    add_task(&mut plan, "Task-1", "Story-1", "Inc-1", &[]);
    let text = report::write(&plan);
    assert_eq!(
        section(&text, "Next Work"),
        ["- Hand off to developer: task Task-1"]
    );
}

#[test]
fn wfst_ar_00085_pending_questions_show_id_item_text_options_and_default() {
    let text = report::write(&ordered_plan());
    let questions = section(&text, "Pending Questions");
    assert_eq!(
        questions[0],
        "- Q-2 about Task-3: Synthetic question Q-2? Options: yes, no. Default: yes."
    );
    // An answered question is no longer pending.
    assert!(!text.contains("- Q-9 about"));
}

#[test]
fn wfst_ar_00085_increments_show_done_state() {
    let mut plan = ordered_plan();
    let text = report::write(&plan);
    assert_eq!(
        section(&text, "Increments"),
        ["- Inc-2: not done", "- Inc-1: not done"]
    );
    plan.retire_story(&id("Story-3")).unwrap();
    let text = report::write(&plan);
    assert_eq!(
        section(&text, "Increments"),
        ["- Inc-2: done", "- Inc-1: not done"]
    );
}

#[test]
fn wfst_ar_00085_stories_show_story_state() {
    let text = report::write(&ordered_plan());
    let stories = section(&text, "Stories");
    assert!(stories[0].starts_with("- Story-1: done, increment Inc-2"));
    assert!(stories[1].starts_with("- Story-3: waiting, increment Inc-2"));
    assert!(stories[2].starts_with("- Story-2: planned, increment Inc-1"));
}

#[test]
fn wfst_ar_00085_tasks_show_state_wait_reason_and_dependencies() {
    let text = report::write(&ordered_plan());
    let tasks = section(&text, "Tasks");
    assert!(tasks[0].starts_with("- Task-1: done,"), "{}", tasks[0]);
    assert!(tasks[0].ends_with("depends on none"), "{}", tasks[0]);
    assert!(tasks[1].starts_with("- Task-3: waiting,"), "{}", tasks[1]);
    assert!(
        tasks[1].ends_with(", waits: Waits for the product owner"),
        "{}",
        tasks[1]
    );
    assert!(tasks[2].starts_with("- Task-2: planned,"), "{}", tasks[2]);
    assert!(tasks[2].ends_with("depends on Task-1"), "{}", tasks[2]);
}

#[test]
fn wfst_ar_00085_coverage_lists_only_approved_requirements() {
    let text = report::write(&ordered_plan());
    assert_eq!(
        section(&text, "Requirement Coverage"),
        [
            "- Req-1: implemented, verified, covering tasks Task-1 done",
            "- Req-2: not implemented, not verified, covering tasks none",
            "- Req-3: not implemented, not verified, covering tasks none",
        ]
    );
}

#[test]
fn wfst_ar_00085_every_answer_is_shown() {
    let text = report::write(&ordered_plan());
    let answers = section(&text, "Answers");
    assert_eq!(answers.len(), 2);
    assert_eq!(
        answers[0],
        "- 2026-11-29, orchestrator, about plan, approves the plan: \
         Question about plan? Answer: Approved."
    );
    assert_eq!(
        answers[1],
        "- 2026-11-29, orchestrator, about Task-3, question Q-9: \
         Question about Task-3? Answer: Wait."
    );
}

#[test]
fn wfst_ar_00085_empty_plan_report_has_every_part() {
    let text = report::write(&Plan::default());
    for heading in [
        "Pending Questions",
        "Increments",
        "Stories",
        "Tasks",
        "Requirement Coverage",
        "Answers",
    ] {
        assert_eq!(section(&text, heading), ["- none"], "{heading}");
    }
}

// WFST-AR-00025: order within each part.

#[test]
fn wfst_ar_00025_increments_stories_and_tasks_in_plan_order() {
    let text = report::write(&ordered_plan());
    let ids = |heading: &str| -> Vec<String> {
        section(&text, heading)
            .iter()
            .map(|line| line[2..].split(':').next().unwrap().to_owned())
            .collect()
    };
    assert_eq!(ids("Increments"), ["Inc-2", "Inc-1"]);
    assert_eq!(ids("Stories"), ["Story-1", "Story-3", "Story-2"]);
    assert_eq!(ids("Tasks"), ["Task-1", "Task-3", "Task-2"]);
}

#[test]
fn wfst_ar_00025_deferred_story_comes_last() {
    let mut plan = ordered_plan();
    plan.defer_story(&id("Story-1")).unwrap();
    let text = report::write(&plan);
    let stories = section(&text, "Stories");
    assert!(stories[2].starts_with("- Story-1: deferred, no increment"));
}

#[test]
fn wfst_ar_00025_questions_and_answers_in_recorded_order() {
    let text = report::write(&ordered_plan());
    let questions: Vec<&str> = section(&text, "Pending Questions")
        .iter()
        .map(|line| line.split(' ').nth(1).unwrap())
        .collect();
    assert_eq!(questions, ["Q-2", "Q-1"]);
    let answers = section(&text, "Answers");
    assert!(answers[0].contains("about plan"));
    assert!(answers[1].contains("about Task-3"));
}

#[test]
fn wfst_ar_00025_requirements_in_id_order() {
    let text = report::write(&ordered_plan());
    let ids: Vec<&str> = section(&text, "Requirement Coverage")
        .iter()
        .map(|line| line[2..].split(':').next().unwrap())
        .collect();
    assert_eq!(ids, ["Req-1", "Req-2", "Req-3"]);
}

// WFST-AR-00038: one line per answer.

/// The answer text of the security review: a line feed, a literal backslash and `n`,
/// a literal backslash and `t`, a comma, and `key=value` text,
/// plus text that looks like further report lines.
const HOSTILE_ANSWER: &str = "First line\nliteral \\n and \\t, a comma, key=value\
     \n## Tasks\n- Task-99: done, story Story-9\n\\";

fn hostile_plan() -> Plan {
    let mut plan = Plan::default();
    plan.record_answer(answer("plan", None, false, HOSTILE_ANSWER))
        .unwrap();
    plan.record_answer(answer("plan", None, false, "Second answer."))
        .unwrap();
    plan
}

#[test]
fn wfst_ar_00038_answer_with_line_feeds_is_one_escaped_line() {
    let text = report::write(&hostile_plan());
    let answers = section(&text, "Answers");
    assert_eq!(answers.len(), 2, "{answers:?}");
    let expected = r"First line\nliteral \\n and \\t, a comma, key=value\n## Tasks\n- Task-99: done, story Story-9\n\\";
    assert!(
        answers[0].ends_with(&format!("Answer: {expected}")),
        "{}",
        answers[0]
    );
    assert!(answers[1].ends_with("Answer: Second answer."));
}

#[test]
fn wfst_ar_00038_answer_text_cannot_add_report_lines() {
    let text = report::write(&hostile_plan());
    assert_eq!(text.matches("\n## Tasks\n").count(), 1);
    assert!(!text.lines().any(|line| line.starts_with("- Task-99")));
    assert_eq!(section(&text, "Tasks"), ["- none"]);
    // Every line of the report has no control character, so line tools see each item.
    assert!(!text.chars().any(|c| c.is_control() && c != '\n'));
}

#[test]
fn wfst_ar_00038_literal_backslash_n_differs_from_line_feed() {
    let mut plan = Plan::default();
    plan.record_answer(answer("plan", None, false, "a\nb"))
        .unwrap();
    plan.record_answer(answer("plan", None, false, r"a\nb"))
        .unwrap();
    let text = report::write(&plan);
    let answers = section(&text, "Answers");
    assert!(answers[0].ends_with(r"Answer: a\nb"), "{}", answers[0]);
    assert!(answers[1].ends_with(r"Answer: a\\nb"), "{}", answers[1]);
}

#[test]
fn wfst_ar_00038_report_escapes_answer_like_state_file() {
    // The state file escapes the same characters, so one reader can decode both.
    let plan = hostile_plan();
    let state = devtools::store::write(&plan);
    let report_text = report::write(&plan);
    let escaped_in_report = devtools::store::escape_line(HOSTILE_ANSWER);
    assert!(report_text.contains(&escaped_in_report));
    // The state file additionally escapes commas, for its lists.
    assert!(state.contains(&escaped_in_report.replace(',', r"\,")));
}

#[test]
fn wfst_ar_00038_escape_line_handles_only_backslash_and_line_feed() {
    use devtools::store::escape_line;
    assert_eq!(escape_line("plain, text"), "plain, text");
    assert_eq!(escape_line("a\nb"), r"a\nb");
    assert_eq!(escape_line(r"a\b"), r"a\\b");
    assert_eq!(escape_line("\\\n"), r"\\\n");
    assert_eq!(escape_line(""), "");
}

// WFST-AR-00047: free text shows as typed in a Markdown viewer.

/// Markdown and HTML that a viewer would otherwise render, hide, or link.
const MARKUP: &str = r"<b>&amp; [x](http://example) `code` <!-- hidden --> \[y]";
/// `MARKUP` after the escapes of WFST-AR-00038 and then WFST-AR-00047.
const MARKUP_ESCAPED: &str =
    r"&lt;b&gt;&amp;amp; \[x\](http://example) \`code\` &lt;!-- hidden --&gt; \\\[y\]";

/// The fields of WFST-AR-00047 in one plan, each holding `MARKUP`.
fn plan_with_markup_everywhere() -> Plan {
    let mut plan = Plan::default();
    plan.set_requirement_status(id("Req-1"), RequirementStatus::Draft, None)
        .unwrap();
    plan.set_requirement_status(id("Req-1"), RequirementStatus::Approved, None)
        .unwrap();
    add_story(&mut plan, "Story-1", "Inc-1");
    add_task(&mut plan, "Task-1", "Story-1", "Inc-1", &[]);
    plan.record_answer(Answer {
        date: id(&format!("Date {MARKUP}")),
        agent: id(&format!("Agent {MARKUP}")),
        question: id(&format!("Question {MARKUP}")),
        answer: id(&format!("Answer {MARKUP}\nsecond line \\ end")),
        item_key: id("plan"),
        question_id: None,
        approves_plan: true,
    })
    .unwrap();
    change(
        &mut plan,
        "Task-1",
        TaskState::Waiting,
        Some(&format!("Wait {MARKUP}")),
    );
    plan.add_question(NewQuestion {
        id: id("Q-1"),
        item_key: id("Task-1"),
        text: id(&format!("Text {MARKUP}")),
        options: vec![
            id(&format!("Option {MARKUP}")),
            id(&format!("Default {MARKUP}")),
        ],
        default: id(&format!("Default {MARKUP}")),
    })
    .unwrap();
    plan
}

#[test]
fn wfst_ar_00047_each_markup_character_is_escaped() {
    use devtools::report::escape_free_text;
    assert_eq!(escape_free_text("<"), "&lt;");
    assert_eq!(escape_free_text(">"), "&gt;");
    assert_eq!(escape_free_text("&"), "&amp;");
    assert_eq!(escape_free_text("["), r"\[");
    assert_eq!(escape_free_text("]"), r"\]");
    assert_eq!(escape_free_text("`"), r"\`");
    // The escapes of WFST-AR-00038 come first,
    // so their backslashes are not doubled again.
    assert_eq!(escape_free_text("\\"), r"\\");
    assert_eq!(escape_free_text("\n"), r"\n");
    assert_eq!(escape_free_text("a\n<\\["), r"a\n&lt;\\\[");
    assert_eq!(escape_free_text("plain, text"), "plain, text");
    assert_eq!(escape_free_text(MARKUP), MARKUP_ESCAPED);
}

#[test]
fn wfst_ar_00047_every_free_text_field_is_escaped_in_the_report() {
    let text = report::write(&plan_with_markup_everywhere());
    let questions = section(&text, "Pending Questions");
    assert_eq!(
        questions[0],
        format!(
            "- Q-1 about Task-1: Text {MARKUP_ESCAPED} Options: Option {MARKUP_ESCAPED}, Default {MARKUP_ESCAPED}. \
             Default: Default {MARKUP_ESCAPED}."
        )
    );
    let tasks = section(&text, "Tasks");
    assert!(
        tasks[0].ends_with(&format!(", waits: Wait {MARKUP_ESCAPED}")),
        "{}",
        tasks[0]
    );
    let answers = section(&text, "Answers");
    assert_eq!(
        answers[0],
        format!(
            "- Date {MARKUP_ESCAPED}, Agent {MARKUP_ESCAPED}, about plan, approves the plan: \
             Question {MARKUP_ESCAPED} Answer: Answer {MARKUP_ESCAPED}\\nsecond line \\\\ end"
        )
    );
}

#[test]
fn wfst_ar_00047_report_holds_no_unescaped_markup() {
    let text = report::write(&plan_with_markup_everywhere());
    assert!(!text.contains('<'), "{text}");
    assert!(!text.contains('>'), "{text}");
    assert!(!text.contains("<!--"));
    // Every `&` starts an entity, and every bracket or backtick follows a backslash.
    for (index, c) in text.char_indices() {
        match c {
            '&' => assert!(
                ["&lt;", "&gt;", "&amp;"]
                    .iter()
                    .any(|entity| text[index..].starts_with(entity)),
                "bare & at {index}"
            ),
            '[' | ']' | '`' => {
                let backslashes = text[..index]
                    .chars()
                    .rev()
                    .take_while(|c| *c == '\\')
                    .count();
                assert_eq!(backslashes % 2, 1, "unescaped {c} at {index}");
            }
            _ => {}
        }
    }
}

#[test]
fn wfst_ar_00047_wait_reason_in_plan_waiting_next_work_is_escaped() {
    let mut plan = Plan::default();
    add_story(&mut plan, "Story-1", "Inc-1");
    plan.set_requirement_status(id("Req-1"), RequirementStatus::Draft, None)
        .unwrap();
    plan.set_requirement_status(id("Req-1"), RequirementStatus::Approved, None)
        .unwrap();
    add_task(&mut plan, "Task-1", "Story-1", "Inc-1", &[]);
    plan.record_answer(answer("plan", None, true, "Approved."))
        .unwrap();
    change(
        &mut plan,
        "Task-1",
        TaskState::Waiting,
        Some(&format!("Wait {MARKUP}")),
    );
    let text = report::write(&plan);
    assert_eq!(
        section(&text, "Next Work"),
        [format!("- Plan waiting: task Task-1 waits: Wait {MARKUP_ESCAPED}").as_str()]
    );
}

#[test]
fn wfst_ar_00047_identifiers_and_structure_are_not_escaped() {
    // Identifiers hold none of the escaped characters, so only free text changes.
    let text = report::write(&plain_plan());
    assert!(text.contains("- Story-1: planned, increment Inc-1"));
    assert!(text.starts_with("# Plan Status\n"));
}

fn plain_plan() -> Plan {
    let mut plan = Plan::default();
    plan.set_requirement_status(id("Req-1"), RequirementStatus::Draft, None)
        .unwrap();
    plan.set_requirement_status(id("Req-1"), RequirementStatus::Approved, None)
        .unwrap();
    add_story(&mut plan, "Story-1", "Inc-1");
    add_task(&mut plan, "Task-1", "Story-1", "Inc-1", &[]);
    plan
}
