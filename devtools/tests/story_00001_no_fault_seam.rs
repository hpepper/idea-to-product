//! Story acceptance re-check of WFST-AR-00167 for WFST-STORY-00001:
//! no caller input makes a write or a directory sync of the tool fail on purpose.
//!
//! WFST-AR-00167 in `devtools/docs/REQUIREMENTS.md` is verified by inspection;
//! DD-018 in `devtools/docs/DESIGN.md` records why the tool has no fault seam.
//! These tests back the inspection: the source guards fail when a later change adds
//! an environment read, a Cargo feature, a build script, or conditional code outside
//! the unit test modules, and the process tests show that fault-like flags are refused
//! and that the environment does not change what a save writes.
//! All data is synthetic.

mod cli_support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use cli_support::{App, tree};

const MANIFEST_DIR: &str = env!("CARGO_MANIFEST_DIR");

/// Every Rust source file below `src`, sorted.
fn source_files() -> Vec<PathBuf> {
    fn walk(dir: &Path, files: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, files);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                files.push(path);
            }
        }
    }
    let mut files = Vec::new();
    walk(&Path::new(MANIFEST_DIR).join("src"), &mut files);
    files.sort();
    assert!(!files.is_empty(), "no source files found");
    files
}

/// The code lines of a source file, without line comments and doc comments.
fn code_lines(path: &Path) -> Vec<(usize, String)> {
    fs::read_to_string(path)
        .unwrap()
        .lines()
        .enumerate()
        .filter_map(|(index, line)| {
            let code = line.split("//").next().unwrap_or("").trim().to_owned();
            (!code.is_empty()).then_some((index + 1, code))
        })
        .collect()
}

/// The only environment input of the tool is its argument list, read in `main`.
#[test]
fn wfst_ar_00167_source_reads_no_environment_variable() {
    let forbidden = [
        "env::var",
        "env::vars",
        "env::var_os",
        "env::vars_os",
        "env::current_dir",
        "env::home_dir",
        "env::temp_dir",
        "option_env!",
        "env!(",
        "getenv",
    ];
    let mut argument_reads = Vec::new();
    for path in source_files() {
        for (line, code) in code_lines(&path) {
            // Cargo sets the package metadata at build time, so a caller cannot change it.
            let code = code.replace("env!(\"CARGO_PKG_", "");
            for word in forbidden {
                assert!(
                    !code.contains(word),
                    "{}:{line} reads the environment with {word}: {code}",
                    path.display()
                );
            }
            if code.contains("env::") {
                assert!(
                    code.contains("std::env::args_os()"),
                    "{}:{line} uses std::env beyond the argument list: {code}",
                    path.display()
                );
                argument_reads.push(path.clone());
            }
        }
    }
    assert_eq!(
        argument_reads,
        vec![Path::new(MANIFEST_DIR).join("src/bin/planstatemachine.rs")],
        "the argument list must be read once, in main"
    );
}

/// No Cargo feature, dependency, or build script can add code to a release build.
#[test]
fn wfst_ar_00167_manifest_has_no_feature_dependency_or_build_script() {
    let root = Path::new(MANIFEST_DIR);
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    let mut section = String::new();
    for line in manifest.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') {
            section = line.to_owned();
            assert!(
                !section.contains("features"),
                "Cargo.toml declares a feature section: {section}"
            );
            continue;
        }
        assert!(
            !section.contains("dependencies"),
            "Cargo.toml {section} holds an entry: {line}"
        );
        assert!(
            !(section == "[package]" && line.starts_with("build")),
            "Cargo.toml names a build script: {line}"
        );
    }
    assert!(!root.join("build.rs").exists(), "build.rs exists");
    assert!(
        !root.join(".cargo").exists(),
        ".cargo configuration exists in devtools"
    );
}

/// Conditional code exists only as the unit test module at the end of a file,
/// which a release build leaves out, so no test hook reaches the binary.
#[test]
fn wfst_ar_00167_conditional_code_is_only_the_trailing_unit_test_module() {
    for path in source_files() {
        let lines = code_lines(&path);
        for (position, (line, code)) in lines.iter().enumerate() {
            assert!(
                !code.contains("cfg!("),
                "{}:{line} branches on a cfg: {code}",
                path.display()
            );
            if !code.contains("cfg") || !code.starts_with("#[") && !code.starts_with("#![") {
                continue;
            }
            assert_eq!(
                code,
                "#[cfg(test)]",
                "{}:{line} holds conditional code other than the test module",
                path.display()
            );
            let module = lines.get(position + 1).map(|(_, next)| next.as_str());
            assert_eq!(
                module,
                Some("mod tests {"),
                "{}:{line}: #[cfg(test)] must open the unit test module",
                path.display()
            );
            let rest: Vec<&str> = lines[position + 1..]
                .iter()
                .map(|(_, text)| text.as_str())
                .collect();
            let opened = rest
                .iter()
                .map(|text| text.matches('{').count())
                .sum::<usize>();
            let closed = rest
                .iter()
                .map(|text| text.matches('}').count())
                .sum::<usize>();
            assert_eq!(
                opened,
                closed,
                "{}:{line}: the test module must run to the end of the file",
                path.display()
            );
            assert_eq!(
                rest.iter().filter(|text| text.contains("cfg")).count(),
                0,
                "{}: a second cfg follows the test module",
                path.display()
            );
            break;
        }
    }
}

fn binary(app: &App, args: &[&str], env: &[(&str, &str)], clear: bool) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_planstatemachine"));
    if clear {
        command.env_clear();
    }
    command
        .args(args)
        .args(["--app", &app.app_arg()])
        .envs(env.iter().copied())
        .output()
        .unwrap()
}

const ADD_STORY: [&str; 10] = [
    "story",
    "add",
    "--id",
    "Story-1",
    "--increment",
    "Inc-1",
    "--by",
    "planner",
    "--request",
    "planner-r0",
];

/// A flag that names a fault is an unknown flag: refused, and nothing is written.
#[test]
fn wfst_ar_00167_fault_like_flags_are_refused_and_change_nothing() {
    let app = App::new("wfst_ar_00167_fault_flags");
    let baseline = binary(&app, &ADD_STORY, &[], false);
    assert_eq!(baseline.status.code(), Some(0), "{baseline:?}");
    let state = fs::read(app.state()).unwrap();
    let report = fs::read(app.report()).unwrap();
    let files = tree(&app.docs());
    let flags = [
        "--fail-write",
        "--fail-sync",
        "--fail-rename",
        "--fault",
        "--inject-fault",
        "--no-sync",
        "--simulate-failure",
        "--test-fault",
    ];
    for flag in flags {
        for value in [None, Some("1")] {
            let mut args = vec![
                "story",
                "add",
                "--id",
                "Story-2",
                "--increment",
                "Inc-1",
                "--by",
                "planner",
                "--request",
                "planner-r1",
                flag,
            ];
            args.extend(value);
            let output = binary(&app, &args, &[], false);
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert_eq!(output.status.code(), Some(4), "{args:?}: {stderr}");
            assert!(stderr.starts_with("400 "), "{args:?}: {stderr}");
            assert!(output.stdout.is_empty(), "{args:?}");
            assert_eq!(fs::read(app.state()).unwrap(), state, "{args:?}");
            assert_eq!(fs::read(app.report()).unwrap(), report, "{args:?}");
            assert_eq!(tree(&app.docs()), files, "{args:?}");
        }
    }
}

/// A save with fault-like environment variables writes exactly what a save with an
/// empty environment writes, and both complete with exit status 0, not 2 or 5.
#[test]
fn wfst_ar_00167_environment_does_not_change_a_save() {
    let fault_env = [
        ("PLANSTATEMACHINE_FAIL_WRITE", "1"),
        ("PLANSTATEMACHINE_FAIL_SYNC", "1"),
        ("PLANSTATEMACHINE_FAIL_RENAME", "1"),
        ("PLANSTATEMACHINE_FAULT", "sync"),
        ("PLANSTATEMACHINE_TEST", "1"),
        ("DEVTOOLS_FAIL_WRITE", "1"),
        ("DEVTOOLS_FAULT", "rename"),
        ("FAIL_WRITE", "1"),
        ("FAIL_SYNC", "1"),
        ("FAULT_INJECTION", "1"),
        ("RUST_TEST", "1"),
    ];
    let quiet = App::new("wfst_ar_00167_env_clear");
    let noisy = App::new("wfst_ar_00167_env_fault");
    let clean = binary(&quiet, &ADD_STORY, &[], true);
    let faulty = binary(&noisy, &ADD_STORY, &fault_env, false);
    assert_eq!(clean.status.code(), Some(0), "{clean:?}");
    assert_eq!(faulty.status.code(), Some(0), "{faulty:?}");
    assert_eq!(clean.stdout, faulty.stdout);
    assert!(faulty.stderr.is_empty(), "{faulty:?}");
    assert_eq!(
        fs::read(quiet.state()).unwrap(),
        fs::read(noisy.state()).unwrap()
    );
    assert_eq!(
        fs::read(quiet.report()).unwrap(),
        fs::read(noisy.report()).unwrap()
    );
    assert_eq!(tree(&quiet.docs()), tree(&noisy.docs()));
}
