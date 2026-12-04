//! Conventions of the devtools build workflow, `.github/workflows/devtools.yml`, DD-012.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`:
//! WFST-AR-00099, WFST-AR-00101 to WFST-AR-00103,
//! and WFST-AR-00105 to WFST-AR-00108 by inspection,
//! WFST-AR-00143 and WFST-AR-00171 for the one test command of CI and `README.md`,
//! and WFST-AR-00110 for the version rule step.
//! The crate takes no YAML dependency, so the tests read the workflow as text,
//! line by line, with the indentation that the workflow uses.
//! The checks mirror the intent of the workflow checks in
//! `gui_editor/tests/test_build_pipeline_config.rs`.
//! Each check also runs against a broken sample, so a check that matches nothing fails.

use std::fs;
use std::path::Path;

fn workflow_text() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(".github")
        .join("workflows")
        .join("devtools.yml");
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn indent_of(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

/// The text of a line without a trailing `#` comment that follows a space.
fn without_comment(line: &str) -> &str {
    match line.find(" #") {
        Some(index) => &line[..index],
        None => line,
    }
    .trim_end()
}

/// The value of `key:` on a line, after an optional `- ` list marker.
fn value_of<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let trimmed = line.trim_start();
    let trimmed = trimmed.strip_prefix("- ").unwrap_or(trimmed);
    trimmed
        .strip_prefix(key)
        .and_then(|rest| rest.strip_prefix(':'))
        .map(|value| without_comment(value).trim())
}

/// The lines indented deeper than the line at `index`, which form its block.
fn block_after(lines: &[&str], index: usize) -> Vec<String> {
    let parent = indent_of(lines[index]);
    lines[index + 1..]
        .iter()
        .take_while(|line| line.trim().is_empty() || indent_of(line) > parent)
        .filter(|line| !line.trim().is_empty())
        .map(|line| (*line).to_owned())
        .collect()
}

/// Each `uses:` value without its comment.
fn uses_values(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| value_of(line, "uses"))
        .map(str::to_owned)
        .collect()
}

/// Matches `owner/repo@<40 lower hex>` or `owner/repo/path@<40 lower hex>`.
fn is_sha_pinned(uses: &str) -> bool {
    let Some((path, sha)) = uses.split_once('@') else {
        return false;
    };
    let segments: Vec<&str> = path.split('/').collect();
    segments.len() >= 2
        && segments.iter().all(|segment| {
            !segment.is_empty()
                && segment
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b))
        })
        && sha.len() == 40
        && sha
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Each `permissions:` key with its grants: the inline value, or the lines of its block.
fn permission_grants(text: &str) -> Vec<Vec<String>> {
    let lines: Vec<&str> = text.lines().collect();
    lines
        .iter()
        .enumerate()
        .filter_map(|(index, line)| {
            let value = value_of(line, "permissions")?;
            Some(if value.is_empty() {
                block_after(&lines, index)
                    .iter()
                    .map(|line| without_comment(line).trim().to_owned())
                    .collect()
            } else {
                vec![value.to_owned()]
            })
        })
        .collect()
}

/// Each `run:` script: the inline value, or the lines of a `|` or `>` block.
fn run_scripts(text: &str) -> Vec<String> {
    let lines: Vec<&str> = text.lines().collect();
    lines
        .iter()
        .enumerate()
        .filter_map(|(index, line)| {
            let trimmed = line.trim_start();
            let trimmed = trimmed.strip_prefix("- ").unwrap_or(trimmed);
            let value = trimmed.strip_prefix("run:")?.trim();
            Some(if value.starts_with('|') || value.starts_with('>') {
                block_after(&lines, index).join("\n")
            } else {
                value.to_owned()
            })
        })
        .collect()
}

/// The steps of every job, each as its block of lines.
fn steps(text: &str) -> Vec<String> {
    let lines: Vec<&str> = text.lines().collect();
    let mut all = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        if value_of(line, "steps") != Some("") {
            continue;
        }
        let block = block_after(&lines, index);
        let item_indent = block.first().map_or(0, |line| indent_of(line));
        let mut current: Option<String> = None;
        for line in block {
            if indent_of(&line) == item_indent && line.trim_start().starts_with("- ") {
                all.extend(current.take());
                current = Some(line);
            } else if let Some(step) = current.as_mut() {
                step.push('\n');
                step.push_str(&line);
            }
        }
        all.extend(current);
    }
    all
}

/// The `timeout-minutes:` of each job, None for a job without one.
fn job_timeouts(text: &str) -> Vec<(String, Option<String>)> {
    let lines: Vec<&str> = text.lines().collect();
    let Some(jobs) = lines.iter().position(|line| *line == "jobs:") else {
        return Vec::new();
    };
    let block = block_after(&lines, jobs);
    let job_indent = block.first().map_or(0, |line| indent_of(line));
    let mut result: Vec<(String, Option<String>)> = Vec::new();
    for line in &block {
        if indent_of(line) == job_indent {
            result.push((line.trim().trim_end_matches(':').to_owned(), None));
        } else if indent_of(line) == job_indent + 2
            && let Some(value) = value_of(line, "timeout-minutes")
            && let Some(last) = result.last_mut()
        {
            last.1 = Some(value.to_owned());
        }
    }
    result
}

fn position_of(steps: &[String], needle: &str) -> usize {
    steps
        .iter()
        .position(|step| step.contains(needle))
        .unwrap_or_else(|| panic!("no step runs '{needle}'"))
}

// The checks, each a function, so the tests can run them on broken samples too.

fn unpinned_actions(text: &str) -> Vec<String> {
    uses_values(text)
        .into_iter()
        .filter(|uses| !is_sha_pinned(uses))
        .collect()
}

fn permissions_are_read_only(text: &str) -> bool {
    let grants = permission_grants(text);
    !grants.is_empty() && grants.iter().all(|grant| grant == &["contents: read"])
}

fn checkouts_keep_no_credentials(text: &str) -> bool {
    let checkouts: Vec<String> = steps(text)
        .into_iter()
        .filter(|step| step.contains("actions/checkout@"))
        .collect();
    !checkouts.is_empty()
        && checkouts.iter().all(|step| {
            step.lines()
                .any(|line| value_of(line, "persist-credentials") == Some("false"))
        })
}

fn runs_with_expressions(text: &str) -> Vec<String> {
    run_scripts(text)
        .into_iter()
        .filter(|script| script.contains("${{"))
        .collect()
}

// WFST-AR-00105: actions pinned to a commit.

#[test]
fn wfst_ar_00105_every_action_is_pinned_to_a_commit_sha() {
    let text = workflow_text();
    assert!(
        !uses_values(&text).is_empty(),
        "the workflow uses no action"
    );
    assert_eq!(unpinned_actions(&text), Vec::<String>::new());
}

#[test]
fn wfst_ar_00105_pin_check_refuses_tags_branches_and_short_shas() {
    let sample = "    steps:\n      - uses: actions/checkout@v4\n      - uses: actions/cache@main\n\
                  \x20     - uses: owner/repo@3d3c42e\n\
                  \x20     - uses: owner/repo@3D3C42E5AAC5BA805825DA76410C181273BA90B1\n\
                  \x20     - uses: docker://alpine:3\n\
                  \x20     - uses: owner/repo@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\n";
    assert_eq!(
        unpinned_actions(sample),
        [
            "actions/checkout@v4",
            "actions/cache@main",
            "owner/repo@3d3c42e",
            "owner/repo@3D3C42E5AAC5BA805825DA76410C181273BA90B1",
            "docker://alpine:3",
        ]
    );
}

// WFST-AR-00106: read-only permissions.

#[test]
fn wfst_ar_00106_permissions_grant_contents_read_only() {
    let text = workflow_text();
    assert!(
        permissions_are_read_only(&text),
        "{:?}",
        permission_grants(&text)
    );
    // The top-level key is the one that applies to every job.
    assert!(text.lines().any(|line| line == "permissions:"));
}

#[test]
fn wfst_ar_00106_permission_check_refuses_wider_grants() {
    for sample in [
        "permissions: read-all\n",
        "permissions: write-all\n",
        "permissions:\n  contents: write\n",
        "permissions:\n  contents: read\n  pull-requests: write\n",
        "permissions:\n  contents: read\njobs:\n  build:\n    permissions:\n      id-token: write\n",
        "jobs:\n  build:\n    runs-on: ubuntu-24.04\n",
    ] {
        assert!(!permissions_are_read_only(sample), "{sample}");
    }
}

// WFST-AR-00107: no credentials after the checkout.

#[test]
fn wfst_ar_00107_checkout_does_not_persist_credentials() {
    let text = workflow_text();
    assert!(checkouts_keep_no_credentials(&text));
    assert!(!text.contains("persist-credentials: true"));
}

#[test]
fn wfst_ar_00107_credential_check_refuses_a_checkout_without_the_setting() {
    let sha = "3d3c42e5aac5ba805825da76410c181273ba90b1";
    let without = format!("    steps:\n      - uses: actions/checkout@{sha}\n      - run: ls\n");
    let with_true = format!(
        "    steps:\n      - uses: actions/checkout@{sha}\n        with:\n\
         \x20         persist-credentials: true\n"
    );
    let setting_on_other_step = format!(
        "    steps:\n      - uses: actions/checkout@{sha}\n      - uses: other/action@{sha}\n\
         \x20       with:\n          persist-credentials: false\n"
    );
    for sample in [without, with_true, setting_on_other_step] {
        assert!(!checkouts_keep_no_credentials(&sample), "{sample}");
    }
}

// WFST-AR-00108: a time limit of 60 minutes.

#[test]
fn wfst_ar_00108_every_job_stops_after_60_minutes() {
    let timeouts = job_timeouts(&workflow_text());
    assert!(!timeouts.is_empty(), "no job found");
    for (job, timeout) in timeouts {
        assert_eq!(timeout.as_deref(), Some("60"), "job {job}");
    }
}

#[test]
fn wfst_ar_00108_timeout_check_finds_a_job_without_a_limit() {
    let sample = "jobs:\n  one:\n    runs-on: x\n    timeout-minutes: 60\n  two:\n    runs-on: x\n";
    assert_eq!(
        job_timeouts(sample),
        [
            ("one".to_owned(), Some("60".to_owned())),
            ("two".to_owned(), None)
        ]
    );
}

// WFST-AR-00114: no expression in a run script.

/// A `${{ }}` expression in a run script is text that a pull request can control,
/// pasted into a shell script; the workflow passes such values through `env` instead.
/// Change-request-7 is resolved by WFST-AR-00114.
#[test]
fn wfst_ar_00114_run_scripts_hold_no_expression() {
    let text = workflow_text();
    let scripts = run_scripts(&text);
    assert!(scripts.len() >= 7, "{scripts:#?}");
    assert_eq!(runs_with_expressions(&text), Vec::<String>::new());
}

#[test]
fn wfst_ar_00114_expression_check_reads_multi_line_run_blocks() {
    let sample = "    steps:\n      - run: echo ok\n      - name: Block\n        run: |\n\
                  \x20         echo one\n          echo ${{ github.head_ref }}\n\
                  \x20     - run: >\n          echo ${{ secrets.TOKEN }}\n\
                  \x20     - run: echo \"${{ github.event.pull_request.title }}\"\n\
                  \x20     - name: Not a run\n        if: ${{ always() }}\n";
    let found = runs_with_expressions(sample);
    assert_eq!(found.len(), 3, "{found:#?}");
    assert!(found[0].contains("echo one"), "{found:#?}");
}

// WFST-AR-00101 to WFST-AR-00103: order and content of the build checks.

#[test]
fn wfst_ar_00101_audit_and_deny_run_before_any_code_compiles() {
    let steps = steps(&workflow_text());
    let audit = position_of(&steps, "cargo-audit audit");
    let deny = position_of(&steps, "cargo-deny");
    let advisory_lists = position_of(&steps, "check_advisory_ignores.sh");
    for compiling in ["cargo fmt", "cargo clippy", "cargo test"] {
        let at = position_of(&steps, compiling);
        assert!(
            audit < at && deny < at && advisory_lists < at,
            "{compiling}"
        );
    }
    assert!(
        steps[audit].contains("--file ../devtools/Cargo.lock"),
        "{}",
        steps[audit]
    );
    assert!(steps[deny].contains("run devtools "), "{}", steps[deny]);
}

#[test]
fn wfst_ar_00102_wfst_ar_00103_checks_fail_on_warnings_and_use_the_lock_file() {
    let steps = steps(&workflow_text());
    let fmt = &steps[position_of(&steps, "cargo fmt")];
    assert!(fmt.contains("cargo fmt --check"), "{fmt}");
    let clippy = &steps[position_of(&steps, "cargo clippy")];
    for flag in ["--locked", "--all-targets", "-D warnings"] {
        assert!(clippy.contains(flag), "{flag}: {clippy}");
    }
    let test = &steps[position_of(&steps, "cargo test")];
    assert!(test.contains("cargo test --locked"), "{test}");
    let deny = &steps[position_of(&steps, "cargo-deny")];
    assert!(
        deny.contains("--locked") && deny.contains("--deny warnings"),
        "{deny}"
    );
    let audit = &steps[position_of(&steps, "cargo-audit audit")];
    assert!(audit.contains("--deny warnings"), "{audit}");
}

// WFST-AR-00099: the events that start the build checks.

/// The paths that start the workflow on every push and every pull request,
/// as both events must list them.
const TRIGGER_PATHS: [&str; 6] = [
    "devtools/**",
    "gui_editor/container/**",
    "gui_editor/deny.toml",
    "gui_editor/.cargo/audit.toml",
    "gui_editor/check_advisory_ignores.sh",
    ".github/workflows/devtools.yml",
];

/// The `paths:` entries of `event` under `on:`, without quotes.
fn trigger_paths(text: &str, event: &str) -> Vec<String> {
    let lines: Vec<&str> = text.lines().collect();
    let Some(on) = lines.iter().position(|line| *line == "on:") else {
        return Vec::new();
    };
    let on_block = block_after(&lines, on);
    let on_lines: Vec<&str> = on_block.iter().map(String::as_str).collect();
    let Some(event_at) = on_lines
        .iter()
        .position(|line| value_of(line, event) == Some(""))
    else {
        return Vec::new();
    };
    let event_block = block_after(&on_lines, event_at);
    let event_lines: Vec<&str> = event_block.iter().map(String::as_str).collect();
    let Some(paths_at) = event_lines
        .iter()
        .position(|line| value_of(line, "paths") == Some(""))
    else {
        return Vec::new();
    };
    block_after(&event_lines, paths_at)
        .iter()
        .filter_map(|line| line.trim_start().strip_prefix("- "))
        .map(|entry| without_comment(entry).trim_matches('"').to_owned())
        .collect()
}

/// Each `event: path` pair of TRIGGER_PATHS that the workflow does not list.
fn missing_trigger_paths(text: &str) -> Vec<String> {
    ["push", "pull_request"]
        .iter()
        .flat_map(|event| {
            let listed = trigger_paths(text, event);
            TRIGGER_PATHS
                .iter()
                .filter(move |path| !listed.iter().any(|entry| entry == *path))
                .map(move |path| format!("{event}: {path}"))
        })
        .collect()
}

#[test]
fn wfst_ar_00099_push_and_pull_request_start_the_checks_for_every_watched_path() {
    let missing = missing_trigger_paths(&workflow_text());
    assert!(missing.is_empty(), "{missing:#?}");
}

#[test]
fn wfst_ar_00099_trigger_check_finds_a_missing_path_and_a_missing_event() {
    let without_policy = "on:\n  push:\n    paths:\n      - \"devtools/**\"\n      - \"gui_editor/container/**\"\n      - \"gui_editor/.cargo/audit.toml\"\n      - \"gui_editor/check_advisory_ignores.sh\"\n      - \".github/workflows/devtools.yml\"\n      - \"gui_editor/deny.toml\"\n";
    let missing = missing_trigger_paths(without_policy);
    // Every path is missing under pull_request, and none under push.
    assert_eq!(missing.len(), TRIGGER_PATHS.len(), "{missing:#?}");
    assert!(
        missing
            .iter()
            .all(|entry| entry.starts_with("pull_request: ")),
        "{missing:#?}"
    );
    let push_without_deny = without_policy.replace("      - \"gui_editor/deny.toml\"\n", "");
    let missing = missing_trigger_paths(&push_without_deny);
    assert!(
        missing.contains(&"push: gui_editor/deny.toml".to_owned()),
        "{missing:#?}"
    );
}

// WFST-AR-00143 and WFST-AR-00171: one test command, run in the tool image.

/// The CI test step and the test command of `devtools/README.md`;
/// `cargo test` exits with a non-zero status when any test fails.
const CI_TEST_COMMAND: &str =
    "run: bash gui_editor/container/tool_image.sh run devtools cargo test --locked";
const DOCUMENTED_TEST_COMMAND: &str =
    "- Test: `cargo test`, as a user other than uid 0, WFST-AR-00171.";

/// The reasons why the step that runs `cargo test` would not fail the job
/// with the exit status of that one command in the tool image.
fn test_step_problems(text: &str) -> Vec<String> {
    let steps = steps(text);
    let test_steps: Vec<&String> = steps
        .iter()
        .filter(|step| step.contains("cargo test"))
        .collect();
    let mut problems = Vec::new();
    if test_steps.len() != 1 {
        problems.push(format!("{} steps run cargo test", test_steps.len()));
    }
    for step in test_steps {
        if !step.lines().any(|line| line.trim() == CI_TEST_COMMAND) {
            problems.push(format!("not the one tool image command: {step}"));
        }
        if step.contains("continue-on-error") {
            problems.push(format!("ignores the exit status: {step}"));
        }
    }
    if text.contains("continue-on-error") {
        problems.push("a step or job ignores its exit status".to_owned());
    }
    problems
}

#[test]
fn wfst_ar_00143_wfst_ar_00171_ci_runs_the_tests_with_one_tool_image_command() {
    let problems = test_step_problems(&workflow_text());
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn wfst_ar_00143_test_step_check_finds_a_split_or_ignored_test_run() {
    let good = format!(
        "jobs:\n  devtools:\n    steps:\n      - name: Test devtools\n        {CI_TEST_COMMAND}\n"
    );
    assert!(test_step_problems(&good).is_empty());
    let ignored = good.replace(
        "      - name: Test devtools\n",
        "      - name: Test devtools\n        continue-on-error: true\n",
    );
    assert!(!test_step_problems(&ignored).is_empty());
    let on_the_runner = good.replace(
        "bash gui_editor/container/tool_image.sh run devtools cargo test --locked",
        "cd devtools && cargo test --locked",
    );
    assert!(!test_step_problems(&on_the_runner).is_empty());
    let split = format!("{good}      - name: Test again\n        run: cargo test --lib\n");
    assert!(!test_step_problems(&split).is_empty());
}

#[test]
fn wfst_ar_00143_wfst_ar_00171_readme_documents_one_test_command_as_non_root() {
    let readme = Path::new(env!("CARGO_MANIFEST_DIR")).join("README.md");
    let text = fs::read_to_string(&readme).unwrap();
    assert!(
        text.lines().any(|line| line == DOCUMENTED_TEST_COMMAND),
        "{}",
        readme.display()
    );
}

// WFST-AR-00110: the version rule step.

#[test]
fn wfst_ar_00110_version_rule_step_runs_the_script_on_pull_requests() {
    let text = workflow_text();
    let steps = steps(&text);
    let version = position_of(&steps, "devtools/check_version.sh");
    let step = &steps[version];
    assert!(
        step.contains("run: bash devtools/check_version.sh \"origin/$BASE_REF\""),
        "{step}"
    );
    assert!(
        step.contains("if: github.event_name == 'pull_request'"),
        "{step}"
    );
    // The base branch name comes through the environment, not into the script text.
    assert!(text.contains("BASE_REF: ${{ github.base_ref }}"));
    // The comparison needs the base branch history.
    let checkout = &steps[position_of(&steps, "actions/checkout@")];
    assert!(checkout.contains("fetch-depth: 0"), "{checkout}");
    // The rule runs before the build steps.
    assert!(version < position_of(&steps, "cargo-audit audit"));
}

#[test]
fn wfst_ar_00110_version_rule_script_exists_and_is_bash() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("check_version.sh");
    let text = fs::read_to_string(&script).unwrap();
    assert!(
        text.starts_with("#!/usr/bin/env bash\n"),
        "{}",
        script.display()
    );
    assert!(text.contains("set -euo pipefail"));
}
