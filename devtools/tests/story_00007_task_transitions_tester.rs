//! Tester cases of Task-11 for WFST-STORY-00007-Criterion-2, task state part.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`: WFST-AR-00140, over the rule of WFST-FR-00013.
//! The developer tests run the command in process and print state names through the code;
//! these cases run the real binary with literal command-line words taken from WFST-FR-00013,
//! so a renamed state word or a changed refusal text fails here.
//! Each test name starts with the requirement ID it verifies.
//! All data is synthetic.

mod cli_support;

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use cli_support::{App, approved_plan, tree};

const STATES: [&str; 6] = [
    "planned",
    "in-progress",
    "verified",
    "waiting",
    "done",
    "retired",
];

/// The task state changes that WFST-FR-00013 lists, in the order of its text.
const ALLOWED: [(&str, &str); 14] = [
    ("planned", "in-progress"),
    ("in-progress", "verified"),
    ("verified", "done"),
    ("verified", "in-progress"),
    ("planned", "waiting"),
    ("in-progress", "waiting"),
    ("verified", "waiting"),
    ("waiting", "planned"),
    ("in-progress", "planned"),
    ("verified", "planned"),
    ("planned", "retired"),
    ("in-progress", "retired"),
    ("verified", "retired"),
    ("waiting", "retired"),
];

/// Runs the real binary inside the test directory, with `--app` appended.
fn bin(app: &App, args: &[&str]) -> Output {
    let app_arg = app.app_arg();
    let mut all = args.to_vec();
    all.extend(["--app", &app_arg]);
    run_in(&app.root, &all)
}

fn run_in(cwd: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_planstatemachine"))
        .current_dir(cwd)
        .args(args)
        .output()
        .unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

fn snapshot(app: &App) -> Vec<(String, Option<Vec<u8>>)> {
    tree(&app.root)
        .into_iter()
        .map(|entry| {
            let content = fs::read(app.root.join(&entry)).ok();
            (entry, content)
        })
        .collect()
}

/// The `task state` command for Task-1, with a wait reason exactly when the target is waiting,
/// so that WFST-FR-00016 and WFST-FR-00023 cannot be the cause of a refusal.
fn state_change<'a>(to: &'a str, request: &'a str) -> Vec<&'a str> {
    let mut args = vec!["task", "state", "--id", "Task-1", "--to", to];
    if to == "waiting" {
        args.extend(["--reason", "Synthetic wait reason"]);
    }
    args.extend(["--request", request, "--by", "orchestrator"]);
    args
}

fn state_of(app: &App) -> String {
    let output = bin(app, &["task", "show", "--id", "Task-1"]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    text(&output.stdout)
        .lines()
        .find_map(|line| line.strip_prefix("State: "))
        .unwrap()
        .to_owned()
}

/// An approved plan whose dependency-free Task-1 is brought to `state` by accepted changes,
/// so only the rule of WFST-FR-00013 can refuse the next change.
fn task_in(test: &str, state: &str) -> App {
    let app = App::new(test);
    approved_plan(&app);
    let path: &[&str] = match state {
        "planned" => &[],
        "in-progress" => &["in-progress"],
        "verified" => &["in-progress", "verified"],
        "done" => &["in-progress", "verified", "done"],
        "waiting" => &["waiting"],
        "retired" => &["retired"],
        other => panic!("no path to {other}"),
    };
    for (step, to) in path.iter().enumerate() {
        let request = format!("Setup-step-{step}");
        let output = bin(&app, &state_change(to, &request));
        assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    }
    assert_eq!(state_of(&app), state);
    app
}

#[test]
fn wfst_ar_00140_matrix_from_fr_00013_has_14_allowed_and_22_refused_pairs() {
    let refused = STATES
        .iter()
        .flat_map(|from| STATES.iter().map(move |to| (*from, *to)))
        .filter(|pair| !ALLOWED.contains(pair))
        .count();
    assert_eq!(ALLOWED.len(), 14);
    assert_eq!(refused, 22);
    for (index, pair) in ALLOWED.iter().enumerate() {
        assert!(
            !ALLOWED[index + 1..].contains(pair),
            "{pair:?} listed twice"
        );
    }
}

#[test]
fn wfst_ar_00140_real_binary_accepts_each_allowed_change_with_literal_state_words() {
    for (index, (from, to)) in ALLOWED.iter().enumerate() {
        let app = task_in(&format!("t11_accept_{index}"), from);
        let output = bin(&app, &state_change(to, "Probe-1"));
        assert_eq!(
            output.status.code(),
            Some(0),
            "{from} -> {to}: {}",
            text(&output.stderr)
        );
        assert!(output.stderr.is_empty(), "{from} -> {to}");
        assert!(
            !output.stdout.is_empty(),
            "{from} -> {to}: no next work answer"
        );
        assert_eq!(state_of(&app), *to, "{from} -> {to}");
        let shown = text(&bin(&app, &["task", "show", "--id", "Task-1"]).stdout);
        assert_eq!(
            shown.contains("Synthetic wait reason"),
            *to == "waiting",
            "{from} -> {to}: wait reason kept only for waiting\n{shown}"
        );
    }
}

#[test]
fn wfst_ar_00140_real_binary_refuses_each_other_change_with_exact_message() {
    let mut checked = 0;
    for from in STATES {
        let app = task_in(&format!("t11_refuse_{from}"), from);
        for to in STATES {
            if ALLOWED.contains(&(from, to)) {
                continue;
            }
            let before = snapshot(&app);
            let output = bin(&app, &state_change(to, "Probe-1"));
            let stderr = text(&output.stderr);
            assert_eq!(output.status.code(), Some(4), "{from} -> {to}: {stderr}");
            assert!(output.stdout.is_empty(), "{from} -> {to}");
            assert_eq!(
                stderr.lines().next().unwrap_or_default(),
                format!("409 Conflict: task Task-1 cannot change from {from} to {to}"),
            );
            assert_eq!(snapshot(&app), before, "{from} -> {to}: files changed");
            checked += 1;
        }
        assert_eq!(state_of(&app), from);
    }
    assert_eq!(checked, 22);
}
