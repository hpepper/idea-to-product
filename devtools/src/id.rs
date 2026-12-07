//! Validated identifier and text types, WFST-AR-00033 and WFST-AR-00034.
//! Design: DD-006 in `devtools/docs/DESIGN.md`.
//!
//! Every caller argument is parsed into one of these types before it reaches the plan.
//! So no separator or control character from input reaches the state file or report.

use std::fmt;
use std::str::FromStr;

use crate::refusal::Refusal;

const IDENTIFIER_MAX_LEN: usize = 64;
const TEXT_MAX_CHARS: usize = 2000;

fn check_identifier(value: &str) -> Result<(), &'static str> {
    let mut chars = value.chars();
    let Some(first) = chars.next() else {
        return Err("empty");
    };
    if value.chars().count() > IDENTIFIER_MAX_LEN {
        return Err("longer than 64 characters");
    }
    if !first.is_ascii_alphanumeric() {
        return Err("must start with a letter or digit");
    }
    if !chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-')) {
        return Err("only letters, digits, '.', '_', and '-' are allowed");
    }
    Ok(())
}

macro_rules! identifier {
    ($(#[$doc:meta])* $name:ident, $kind:literal) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(String);

        impl $name {
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl FromStr for $name {
            type Err = Refusal;

            fn from_str(value: &str) -> Result<Self, Refusal> {
                check_identifier(value)
                    .map(|()| Self(value.to_owned()))
                    .map_err(|reason| Refusal::InvalidIdentifier {
                        kind: $kind,
                        value: value.to_owned(),
                        reason,
                    })
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

identifier!(
    /// Task identifier, for example `Task-12`.
    TaskId,
    "task ID"
);
identifier!(
    /// Story identifier, for example `AREA-STORY-00004`.
    StoryId,
    "story ID"
);
identifier!(
    /// Increment identifier, for example `MVP` or `Inc-2`.
    IncrementId,
    "increment ID"
);
identifier!(
    /// Requirement identifier, for example `AREA-FR-00012`.
    RequirementId,
    "requirement ID"
);
identifier!(
    /// Identifier of a recorded security finding, `Finding-1` and up,
    /// which the tool assigns.
    FindingId,
    "finding ID"
);
identifier!(
    /// Request ID that the caller builds for a state-changing command, DD-003.
    RequestId,
    "request ID"
);
identifier!(
    /// Identifier of a pending product owner question, WFST-FR-00120.
    QuestionId,
    "question ID"
);
identifier!(
    /// Key of the item a product owner answer settles: a task, story, or requirement ID,
    /// or `plan` for the plan approval.
    ItemKey,
    "item key"
);

/// Item key of the plan approval, WFST-FR-00104 and WFST-FR-00126.
/// No story, task, or requirement may use it as its ID, WFST-FR-00128.
pub const PLAN_KEY: &str = "plan";

identifier!(
    /// Stable identifier of a story acceptance criterion or a requirement clause.
    /// WFST-FR-00021 forbids referring to either by its text.
    CriterionId,
    "criterion ID"
);

/// Free text from a caller, such as a wait reason or a change summary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Text(String);

impl Text {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for Text {
    type Err = Refusal;

    fn from_str(value: &str) -> Result<Self, Refusal> {
        check_text(value, false).map(|()| Self(value.to_owned()))
    }
}

/// The answer text of a product owner answer, WFST-AR-00037.
/// The same rules as `Text` apply, except that line feeds are allowed,
/// so that an answer of several lines is recorded verbatim, WFST-FR-00125.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnswerText(String);

impl AnswerText {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for AnswerText {
    type Err = Refusal;

    fn from_str(value: &str) -> Result<Self, Refusal> {
        check_text(value, true).map(|()| Self(value.to_owned()))
    }
}

impl fmt::Display for AnswerText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Checks a logged command argument or command output of the request log:
/// any length, with line feeds and tabs, which the state file escapes,
/// but no other control character and no format character,
/// so that the log cannot hide text or break a line of the state file.
/// Command output holds tabs, because it separates the fields of one line with them.
pub(crate) fn check_logged(value: &str) -> Result<(), &'static str> {
    if value
        .chars()
        .any(|c| c.is_control() && c != '\n' && c != '\t')
    {
        return Err("control characters other than line feeds and tabs are not allowed");
    }
    if value.chars().any(is_invisible_format) {
        return Err("invisible format, direction, and line separator characters are not allowed");
    }
    Ok(())
}

/// Text rules of WFST-AR-00034, with the line feed exception of WFST-AR-00037.
fn check_text(value: &str, allow_line_feed: bool) -> Result<(), Refusal> {
    if value.trim().is_empty() {
        return Err(Refusal::InvalidText { reason: "empty" });
    }
    if value.chars().count() > TEXT_MAX_CHARS {
        return Err(Refusal::InvalidText {
            reason: "longer than 2000 characters",
        });
    }
    if value
        .chars()
        .any(|c| c.is_control() && !(allow_line_feed && c == '\n'))
    {
        return Err(Refusal::InvalidText {
            reason: if allow_line_feed {
                "control characters other than line feeds are not allowed"
            } else {
                "control characters, including tabs and line breaks, are not allowed"
            },
        });
    }
    if value.chars().any(is_invisible_format) {
        return Err(Refusal::InvalidText {
            reason: "invisible format, direction, and line separator characters are not allowed",
        });
    }
    Ok(())
}

/// True when the value holds a control character or an invisible format character,
/// which could hide text or forge a line in a message, a report, or the state file.
pub fn has_hidden_characters(value: &str) -> bool {
    value
        .chars()
        .any(|c| c.is_control() || is_invisible_format(c))
}

/// Escapes control characters, invisible format characters, and backslashes,
/// and nothing else, so a value or path is shown as typed but cannot hide or add a line,
/// WFST-AR-00098.
pub fn escape_hidden(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for c in value.chars() {
        match c {
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\t' => escaped.push_str("\\t"),
            '\r' => escaped.push_str("\\r"),
            _ if c.is_control() || is_invisible_format(c) => escaped.extend(c.escape_unicode()),
            _ => escaped.push(c),
        }
    }
    escaped
}

/// Unicode format characters (category Cf) and the line and paragraph separators
/// (Zl, Zp).
/// `char::is_control` covers only category Cc,
/// yet these characters can hide text, reorder it with a direction override,
/// or split a line in the status report and in a terminal.
/// The ranges follow the Cf, Zl, and Zp lists of Unicode 16.
fn is_invisible_format(c: char) -> bool {
    matches!(
        c,
        '\u{00AD}'
            | '\u{0600}'..='\u{0605}'
            | '\u{061C}'
            | '\u{06DD}'
            | '\u{070F}'
            | '\u{0890}'..='\u{0891}'
            | '\u{08E2}'
            | '\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{2064}'
            | '\u{2066}'..='\u{206F}'
            | '\u{FEFF}'
            | '\u{FFF9}'..='\u{FFFB}'
            | '\u{110BD}'
            | '\u{110CD}'
            | '\u{13430}'..='\u{1343F}'
            | '\u{1BCA0}'..='\u{1BCA3}'
            | '\u{1D173}'..='\u{1D17A}'
            | '\u{E0001}'
            | '\u{E0020}'..='\u{E007F}'
    )
}

impl fmt::Display for Text {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_refuses_empty_and_control_characters() {
        for value in ["", "   ", "a\tb", "a\nb", "a\u{1b}[31mb", "a\rb"] {
            assert!(value.parse::<Text>().is_err(), "{value:?}");
        }
    }

    #[test]
    fn text_refuses_invisible_format_and_separators() {
        // Both endpoints of every range, and every single entry,
        // of the Cf, Zl, and Zp lists.
        let refused = [
            0x00AD, 0x0600, 0x0605, 0x061C, 0x06DD, 0x070F, 0x0890, 0x0891, 0x08E2, 0x180E, 0x200B,
            0x200F, 0x2028, 0x202E, 0x2060, 0x2064, 0x2066, 0x206F, 0xFEFF, 0xFFF9, 0xFFFB,
            0x110BD, 0x110CD, 0x13430, 0x1343F, 0x1BCA0, 0x1BCA3, 0x1D173, 0x1D17A, 0xE0001,
            0xE0020, 0xE007F,
        ];
        for code in refused {
            let c = char::from_u32(code).unwrap();
            assert!(format!("a{c}b").parse::<Text>().is_err(), "U+{code:04X}");
        }
    }

    #[test]
    fn text_accepts_neighbors_of_refused_ranges() {
        let accepted = [
            0x00AC, 0x00AE, 0x0606, 0x180D, 0x2010, 0x2027, 0x202F, 0x2065, 0x2070, 0xFEFE, 0xFFFC,
            0xE0002,
        ];
        for code in accepted {
            let c = char::from_u32(code).unwrap();
            assert!(format!("a{c}b").parse::<Text>().is_ok(), "U+{code:04X}");
        }
    }

    #[test]
    fn text_accepts_ordinary_non_ascii() {
        assert!(
            "Ärger, naïve café, 日本語, emoji 🙂"
                .parse::<Text>()
                .is_ok()
        );
    }

    #[test]
    fn answer_text_keeps_line_feeds_verbatim() {
        let value = "First line.\n\nSecond paragraph.";
        assert_eq!(value.parse::<AnswerText>().unwrap().as_str(), value);
        assert!(value.parse::<Text>().is_err());
    }

    #[test]
    fn answer_text_refuses_other_control_and_format_characters() {
        for value in [
            "a\r\nb",
            "a\tb",
            "a\u{1b}b",
            "a\u{2028}b",
            "a\u{202E}b",
            "\n\n",
            "",
        ] {
            assert!(value.parse::<AnswerText>().is_err(), "{value:?}");
        }
    }

    #[test]
    fn text_length_limit_counts_characters() {
        assert!("é".repeat(2000).parse::<Text>().is_ok());
        assert!("é".repeat(2001).parse::<Text>().is_err());
    }
}
