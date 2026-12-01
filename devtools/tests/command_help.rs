//! The `help` and `version` commands, through `devtools::cli::run` and the real binary.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`:
//! WFST-AR-00062 for the help exception, and WFST-AR-00074 to WFST-AR-00080.
//! Each test name starts with the requirement ID it verifies.
//! Tests marked `ignore` prove an open defect; run them with `cargo test -- --ignored`.
//! All data is synthetic.

mod cli_support;

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::process::Command;

use cli_support::{App, TODAY, assert_refusal};
use devtools::cli::{Outcome, run};

fn run_words(args: &[&str]) -> Outcome {
    let args: Vec<OsString> = args.iter().map(OsString::from).collect();
    run(&args, TODAY)
}

fn accepted(args: &[&str]) -> String {
    let outcome = run_words(args);
    assert_eq!(outcome.exit, 0, "{args:?}: {}", outcome.stderr);
    assert!(outcome.stderr.is_empty(), "{args:?}: {}", outcome.stderr);
    outcome.stdout
}

/// The 24 commands of WFST-AR-00083 and WFST-AR-00093.
const READ_COMMANDS: [&str; 8] = [
    "next",
    "report",
    "task show",
    "story show",
    "answer find",
    "question list",
    "finding find",
    "finding list",
];
const CHANGE_COMMANDS: [&str; 16] = [
    "story add",
    "story defer",
    "story retire",
    "story bring-back",
    "story reopen",
    "task add",
    "task update",
    "task state",
    "acceptance record",
    "question add",
    "answer record",
    "req status",
    "finding record",
    "finding close",
    "finding reopen",
    "import",
];

/// The command lines of the help text: words, then flag usages.
fn help_lines() -> Vec<String> {
    accepted(&["help"])
        .lines()
        .filter_map(|line| line.strip_prefix("  planstatemachine "))
        // The flag forms `--help`, `-h`, and `--version` are checked on their own,
        // by the Defect-9 regression test.
        .filter(|line| !line.starts_with('-'))
        .map(str::to_owned)
        .collect()
}

/// The command words of one help line: every token before the first flag.
fn words_of(line: &str) -> String {
    line.split(' ')
        .take_while(|token| !token.starts_with("--") && !token.starts_with('['))
        .collect::<Vec<_>>()
        .join(" ")
}

/// The flag names of one help line.
fn flags_of(line: &str) -> Vec<String> {
    line.split(' ')
        .filter_map(|token| token.trim_start_matches('[').strip_prefix("--"))
        .map(|name| {
            name.trim_end_matches("]...")
                .trim_end_matches(']')
                .to_owned()
        })
        .collect()
}

// WFST-AR-00075: version.

#[test]
fn wfst_ar_00075_version_command_and_flag_write_the_version() {
    let expected = format!("Version: {}\n", env!("CARGO_PKG_VERSION"));
    assert_eq!(accepted(&["version"]), expected);
    assert_eq!(accepted(&["--version"]), expected);
}

#[test]
fn wfst_ar_00075_binary_version_matches_package_version() {
    let output = Command::new(env!("CARGO_BIN_EXE_planstatemachine"))
        .arg("--version")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!("Version: {}\n", env!("CARGO_PKG_VERSION"))
    );
}

// WFST-AR-00076: full help.

#[test]
fn wfst_ar_00076_help_forms_write_the_same_full_help() {
    let help = accepted(&["help"]);
    assert_eq!(accepted(&["--help"]), help);
    assert_eq!(accepted(&["-h"]), help);
}

#[test]
fn wfst_ar_00076_help_holds_usage_groups_and_exit_statuses_in_order() {
    let help = accepted(&["help"]);
    assert!(help.starts_with("usage: planstatemachine "), "{help}");
    let position = |needle: &str| {
        help.find(needle)
            .unwrap_or_else(|| panic!("help lacks '{needle}':\n{help}"))
    };
    let reading = position("Commands that read the state:");
    let changing = position("Commands that change the state");
    let exit = position("Exit status:");
    assert!(reading < changing && changing < exit);
    for command in READ_COMMANDS {
        let at = position(&format!("  planstatemachine {command} "));
        assert!(
            reading < at && at < changing,
            "{command} not in the read group"
        );
    }
    for command in CHANGE_COMMANDS {
        let at = position(&format!("  planstatemachine {command} "));
        assert!(
            changing < at && at < exit,
            "{command} not in the change group"
        );
    }
    for status in ["0 ", "2 ", "4 ", "5 "] {
        assert!(
            help[exit..].contains(&format!("\n  {status}")),
            "exit {status}"
        );
    }
}

// WFST-AR-00077: help for one command.

#[test]
fn wfst_ar_00077_help_for_each_command_writes_its_usage_only() {
    let lines = help_lines();
    for command in READ_COMMANDS.iter().chain(&CHANGE_COMMANDS) {
        let mut args = vec!["help"];
        args.extend(command.split(' '));
        let text = accepted(&args);
        let listed: Vec<&str> = text
            .lines()
            .filter_map(|line| line.strip_prefix("  planstatemachine "))
            .collect();
        assert_eq!(listed.len(), 1, "{command}: {text}");
        assert_eq!(words_of(listed[0]), *command);
        assert!(lines.iter().any(|line| line == listed[0]), "{command}");
        assert!(!text.contains("Commands that"), "{command}: {text}");
    }
}

/// Regression test for Defect-8:
/// `help help` and `help version` write the usage of those commands.
#[test]
fn wfst_ar_00077_help_for_help_and_version_writes_their_usage() {
    for command in ["help", "version"] {
        let text = accepted(&["help", command]);
        assert!(
            text.contains(&format!("planstatemachine {command}")),
            "{text}"
        );
    }
}

// WFST-AR-00078 and WFST-AR-00079: refusals.

#[test]
fn wfst_ar_00078_help_for_unknown_words_is_not_found() {
    for args in [
        &["help", "nope"][..],
        &["help", "story"][..],
        &["help", "story", "fly"][..],
        &["help", "story", "add", "extra"][..],
        &["help", "Story", "Add"][..],
    ] {
        assert_refusal(&run_words(args), 404, args);
    }
}

#[test]
fn wfst_ar_00079_flag_on_help_or_version_is_a_bad_request() {
    for args in [
        &["help", "--app", "/nonexistent"][..],
        &["help", "next", "--id", "Story-1"][..],
        &["help", "--approves-plan"][..],
        &["version", "--app", "/nonexistent"][..],
        &["version", "--request", "Request-1"][..],
        &["version", "--help"][..],
    ] {
        assert_refusal(&run_words(args), 400, args);
    }
}

#[test]
fn wfst_ar_00079_version_with_more_words_is_a_bad_request() {
    assert_refusal(&run_words(&["version", "extra"]), 400, "version extra");
}

#[test]
fn wfst_ar_00076_help_flags_only_count_alone() {
    let app = App::new("help_flag_with_others");
    for args in [
        vec!["--help", "next"],
        vec!["-h", "next"],
        vec!["--version", "next"],
        vec!["next", "--help"],
        vec!["next", "-h"],
        vec!["--help", "--help"],
    ] {
        assert_refusal(&run_words(&args), 400, &args);
    }
    // `--help` after a command is a flag the command does not know, not a help request.
    let outcome = app.run(&["next", "--help", "now"]);
    assert_refusal(&outcome, 400, "next --help now");
    assert!(outcome.stderr.contains("--help"), "{}", outcome.stderr);
    assert_eq!(app.tree(), vec!["app", "app/docs"]);
}

// WFST-AR-00074: the application directory.

#[test]
fn wfst_ar_00074_every_other_command_needs_the_application_directory() {
    for command in READ_COMMANDS.iter().chain(&CHANGE_COMMANDS) {
        let mut args: Vec<&str> = command.split(' ').collect();
        if CHANGE_COMMANDS.contains(command) {
            args.extend(["--request", "Request-1"]);
        }
        let outcome = run_words(&args);
        assert_refusal(&outcome, 400, &args);
        assert!(outcome.stderr.contains("--"), "{}", outcome.stderr);
    }
    // `help` and `version` need none.
    accepted(&["help"]);
    accepted(&["version"]);
}

// WFST-AR-00062: help is plain text.

#[test]
fn wfst_ar_00062_help_output_ends_with_line_feed_and_holds_no_tab() {
    for args in [&["help"][..], &["help", "task", "state"][..]] {
        let text = accepted(args);
        assert!(text.ends_with('\n'));
        assert!(!text.contains('\t'));
    }
}

// WFST-AR-00080: the help text lists exactly what the tool accepts.

/// A value for a placeholder of the help text.
fn value_for(placeholder: &str, app: &str, request: &str) -> String {
    match placeholder {
        "<application directory>" => app.to_owned(),
        "<request ID>" => request.to_owned(),
        "<ID>" => "Probe-1".to_owned(),
        "<text>" => "Probe text".to_owned(),
        choices => choices.split('|').next().unwrap().to_owned(),
    }
}

/// The arguments of one help line, with every optional and list flag given once.
fn arguments_of(line: &str, app: &str, request: &str) -> Vec<String> {
    let tokens: Vec<&str> = line.split(' ').collect();
    let mut args: Vec<String> = words_of(line).split(' ').map(str::to_owned).collect();
    let mut index = args.len();
    while index < tokens.len() {
        let flag = tokens[index].trim_start_matches('[');
        let name = flag.trim_end_matches("]...").trim_end_matches(']');
        args.push(name.to_owned());
        if flag.ends_with(']') {
            index += 1;
            continue;
        }
        // The placeholder of the value: everything up to the next flag token.
        let mut placeholder = Vec::new();
        index += 1;
        while index < tokens.len() && !tokens[index].trim_start_matches('[').starts_with("--") {
            placeholder.push(tokens[index].trim_end_matches("]...").trim_end_matches(']'));
            index += 1;
        }
        args.push(value_for(&placeholder.join(" "), app, request));
    }
    args
}

/// True when the refusal says the command or a flag is unknown to the parser.
fn unknown_to_parser(outcome: &Outcome) -> bool {
    outcome.stderr.contains("unknown command") || outcome.stderr.contains("takes no flag")
}

#[test]
fn wfst_ar_00080_every_help_line_is_accepted_by_the_parser() {
    let app = App::new("help_lines_accepted");
    let lines = help_lines();
    // 24 commands, plus `help` and `version`.
    assert_eq!(lines.len(), 26, "{lines:#?}");
    for (index, line) in lines.iter().enumerate() {
        let words = words_of(line);
        if words.starts_with("help") || words == "version" {
            continue;
        }
        let request = format!("Request-{index}");
        let args = arguments_of(line, &app.app_arg(), &request);
        let outcome = run_words(&args.iter().map(String::as_str).collect::<Vec<_>>());
        assert!(
            !unknown_to_parser(&outcome),
            "help line refused by the parser: {line}\n{}",
            outcome.stderr
        );
        // Every flag of the line is known: a refusal, if any, is about values or state.
        if outcome.exit != 0 {
            assert!(
                outcome.stderr.starts_with("40"),
                "{line}: {}",
                outcome.stderr
            );
        }
    }
}

#[test]
fn wfst_ar_00080_help_and_version_lines_match_what_is_accepted() {
    let lines = help_lines();
    assert!(
        lines.iter().any(|line| line == "help [<command>]"),
        "{lines:#?}"
    );
    assert!(lines.iter().any(|line| line == "version"), "{lines:#?}");
    accepted(&["help"]);
    accepted(&["help", "next"]);
    accepted(&["version"]);
}

#[test]
fn wfst_ar_00080_parser_accepts_no_command_missing_from_help() {
    let app = App::new("help_commands_complete");
    let listed: BTreeSet<String> = help_lines().iter().map(|line| words_of(line)).collect();
    let mut firsts: BTreeSet<&str> = BTreeSet::new();
    let mut seconds: BTreeSet<&str> = BTreeSet::new();
    let all_words: Vec<String> = listed.iter().cloned().collect();
    for words in &all_words {
        let mut split = words.split(' ');
        firsts.insert(split.next().unwrap());
        if let Some(second) = split.next() {
            seconds.insert(second);
        }
    }
    seconds.extend(["list", "show", "add", "remove", "delete", "edit", "help"]);
    firsts.extend(["requirement", "increment", "finding", "request", "plan"]);
    let mut candidates: Vec<String> = firsts.iter().map(|first| (*first).to_owned()).collect();
    for first in &firsts {
        for second in &seconds {
            candidates.push(format!("{first} {second}"));
        }
    }
    for candidate in candidates {
        // `help` and `version` with further words are tested on their own above.
        if candidate.starts_with("help") || candidate.starts_with("version") {
            continue;
        }
        let mut args: Vec<&str> = candidate.split(' ').collect();
        args.extend(["--app", "placeholder"]);
        let outcome = run_words(&args);
        let parser_knows = !outcome.stderr.contains("unknown command");
        assert_eq!(
            parser_knows,
            listed.contains(&candidate),
            "{candidate}: {}",
            outcome.stderr
        );
    }
    drop(app);
}

#[test]
fn wfst_ar_00080_each_command_accepts_exactly_its_listed_flags() {
    let app = App::new("help_flags_exact");
    let lines = help_lines();
    let every_flag: BTreeSet<String> = lines.iter().flat_map(|line| flags_of(line)).collect();
    for line in &lines {
        let words = words_of(line);
        if words.starts_with("help") || words == "version" {
            continue;
        }
        let own: BTreeSet<String> = flags_of(line).into_iter().collect();
        let mut extra: BTreeSet<String> = every_flag.clone();
        extra.extend(["help".to_owned(), "date".to_owned(), "version".to_owned()]);
        for flag in &extra {
            if flag == "app" {
                continue;
            }
            let mut args: Vec<String> = words.split(' ').map(str::to_owned).collect();
            args.extend(["--app".to_owned(), app.app_arg()]);
            // A change needs its request ID before the parser looks at other flags.
            if own.contains("request") && flag != "request" {
                args.extend(["--request".to_owned(), "Request-1".to_owned()]);
            }
            args.push(format!("--{flag}"));
            if !matches!(
                flag.as_str(),
                "approves-plan"
                    | "clear-findings"
                    | "clear-depends"
                    | "clear-done-when"
                    | "clear-covers"
            ) {
                args.push("Probe-1".to_owned());
            }
            let outcome = run_words(&args.iter().map(String::as_str).collect::<Vec<_>>());
            let unknown = outcome.stderr.contains("takes no flag")
                || outcome.stderr.contains("takes no request ID");
            assert_eq!(
                unknown,
                !own.contains(flag),
                "{words} --{flag}: {}",
                outcome.stderr
            );
        }
    }
}

/// Regression test for Defect-9:
/// the help text lists `--help`, `-h`, and `--version`, which the tool accepts alone.
#[test]
fn wfst_ar_00080_help_lists_the_help_and_version_flags() {
    let help = accepted(&["help"]);
    for flag in ["--help", "-h", "--version"] {
        let listed = help
            .split(|c: char| c.is_whitespace() || c == '|' || c == '[' || c == ']')
            .any(|token| token == flag);
        assert!(listed, "help does not list {flag}:\n{help}");
    }
}
