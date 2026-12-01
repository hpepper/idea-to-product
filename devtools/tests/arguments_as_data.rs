//! WFST-AR-00031, WFST-AR-00033, WFST-AR-00034, WFST-AR-00071, and WFST-AR-00098:
//! arguments are validated data.
//!
//! WFST-AR-00031: no argument is passed to a shell or interpreter.
//! The identifier and text types of DD-006 are the boundary every argument passes.
//! Inspection covers the rest: the library starts no process and runs no shell.

use devtools::id::{CriterionId, IncrementId, RequirementId, StoryId, TaskId, Text};
use devtools::model::{RequirementStatus, TaskKind, TaskState};
use devtools::refusal::Refusal;

const HOSTILE_VALUES: [&str; 14] = [
    "Task-1; rm -rf ~",
    "$(id)",
    "`id`",
    "Task-1 | cat",
    "Task-1 && true",
    "Task-1>out",
    "../../etc/passwd",
    "/etc/passwd",
    "..",
    "' OR '1'='1",
    "<script>alert(1)</script>",
    "[x](javascript:alert(1))",
    "Task-1\u{0}",
    "\u{422}-1",
];

#[test]
fn wfst_ar_00031_identifiers_refuse_shell_path_sql_and_markup_values() {
    for value in HOSTILE_VALUES {
        assert!(value.parse::<TaskId>().is_err(), "task {value:?}");
        assert!(value.parse::<StoryId>().is_err(), "story {value:?}");
        assert!(value.parse::<IncrementId>().is_err(), "increment {value:?}");
        assert!(
            value.parse::<RequirementId>().is_err(),
            "requirement {value:?}"
        );
        assert!(value.parse::<CriterionId>().is_err(), "criterion {value:?}");
    }
}

/// Text keeps shell and markup characters verbatim:
/// the tool stores them, it does not run them.
#[test]
fn wfst_ar_00031_text_keeps_shell_and_markup_characters_verbatim() {
    for value in [
        "$(id) `id` ; | && > <",
        "<script>alert(1)</script>",
        "' OR '1'='1",
    ] {
        assert_eq!(value.parse::<Text>().unwrap().as_str(), value);
    }
}

/// Applies one check to every identifier type, so no type drifts from WFST-AR-00033.
fn identifier_results(value: &str) -> [bool; 5] {
    [
        value.parse::<TaskId>().is_ok(),
        value.parse::<StoryId>().is_ok(),
        value.parse::<IncrementId>().is_ok(),
        value.parse::<RequirementId>().is_ok(),
        value.parse::<CriterionId>().is_ok(),
    ]
}

#[test]
fn wfst_ar_00033_identifier_length_endpoints() {
    for (value, accepted) in [
        (String::new(), false),
        ("a".to_owned(), true),
        ("7".to_owned(), true),
        ("a".repeat(64), true),
        (format!("A{}", "-".repeat(63)), true),
        ("a".repeat(65), false),
        ("a".repeat(1000), false),
    ] {
        assert_eq!(
            identifier_results(&value),
            [accepted; 5],
            "length {}",
            value.len()
        );
    }
}

#[test]
fn wfst_ar_00033_identifier_alphabet_and_first_character() {
    let alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789._-";
    for c in alphabet.chars() {
        let first_allowed = c.is_ascii_alphanumeric();
        assert_eq!(
            identifier_results(&format!("{c}x")),
            [first_allowed; 5],
            "{c:?} first"
        );
        assert_eq!(
            identifier_results(&format!("x{c}")),
            [true; 5],
            "{c:?} later"
        );
    }
    for c in [
        ' ', ',', '=', '/', '\\', '+', ':', '#', '*', '\'', '"', '\u{e9}', '\u{0}',
    ] {
        assert_eq!(identifier_results(&format!("x{c}")), [false; 5], "{c:?}");
    }
}

/// One sample of each refused class through the public type;
/// the range endpoints of Cf, Zl, and Zp are unit tests in `src/id.rs`.
#[test]
fn wfst_ar_00034_text_length_whitespace_and_character_categories() {
    let accepted = [
        "x".to_owned(),
        "\u{e9}".repeat(2000),
        " x\u{a0}y ".to_owned(),
    ];
    for value in &accepted {
        assert_eq!(value.parse::<Text>().unwrap().as_str(), value);
    }
    let refused = [
        String::new(),
        "x".repeat(2001),
        " \u{a0}\u{3000}".to_owned(),
        "a\u{7}b".to_owned(),
        "a\u{202e}b".to_owned(),
        "a\u{2028}b".to_owned(),
        "a\u{2029}b".to_owned(),
    ];
    for value in &refused {
        let refusal = value.parse::<Text>().unwrap_err();
        assert!(matches!(refusal, Refusal::InvalidText { .. }), "{value:?}");
    }
}

/// Refusals that repeat a caller value, built from a given value.
fn refusals_repeating(value: &str) -> [Refusal; 4] {
    [
        value.parse::<TaskId>().unwrap_err(),
        value.parse::<TaskKind>().unwrap_err(),
        value.parse::<TaskState>().unwrap_err(),
        value.parse::<RequirementStatus>().unwrap_err(),
    ]
}

#[test]
fn wfst_ar_00098_refusal_message_escapes_the_value() {
    let value = "a\u{1b}[2J\u{202e}\u{2028}\n'\"é";
    for refusal in refusals_repeating(value) {
        let message = refusal.to_string();
        assert!(
            !message
                .chars()
                .any(|c| c.is_control() || matches!(c, '\u{202e}' | '\u{2028}')),
            "{message:?}"
        );
        assert!(
            message.contains(r#"a\u{1b}[2J\u{202e}\u{2028}\n'"é"#),
            "{message}"
        );
    }
}

/// A backslash is doubled, so that a typed `\n` cannot pass for an escaped line feed,
/// as Change-request-6 resolved in WFST-AR-00098.
#[test]
fn wfst_ar_00098_backslash_is_doubled() {
    let value = r"C:\new";
    for refusal in refusals_repeating(value) {
        let message = refusal.to_string();
        assert!(message.contains(r"C:\\new"), "{message}");
    }
}

#[test]
fn wfst_ar_00071_refusal_message_shows_at_most_64_characters() {
    let head = format!("!{}", "y".repeat(63));
    for refusal in refusals_repeating(&head) {
        assert!(refusal.to_string().contains(&head), "{refusal}");
    }
    let long = format!("{head}{}", "z".repeat(100_000));
    for refusal in refusals_repeating(&long) {
        let message = refusal.to_string();
        assert!(message.contains(&head), "{message}");
        assert!(!message.contains('z'), "{message}");
        assert!(message.len() < 300, "message has {} bytes", message.len());
    }
}

/// The cut counts characters of the value, not bytes of the escaped form.
#[test]
fn wfst_ar_00071_cut_counts_characters_before_escaping() {
    let value = format!("{}{}", "\u{1b}".repeat(64), "q");
    let message = value.parse::<TaskKind>().unwrap_err().to_string();
    assert_eq!(message.matches(r"\u{1b}").count(), 64, "{message}");
    assert!(!message.contains('q'), "{message}");
}
