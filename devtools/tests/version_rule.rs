//! The version rule of `devtools/check_version.sh`, WFST-AR-00110:
//! a branch that changes the devtools code or manifest raises the package version
//! above the version on the base branch.
//! Exit status 0 when the rule holds, 1 when it is broken, 2 on a usage or input error.
//!
//! Each test builds a fresh git repository under `std::env::temp_dir()`,
//! with a base commit and a branch commit, and runs the script with `bash`.
//! Git reads no global or system configuration, so the tests need none.
//! All data is synthetic.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// A fresh git repository, removed on drop.
struct Repo {
    dir: PathBuf,
}

impl Repo {
    fn new(test: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("devtools-version-{}-{test}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let repo = Self { dir };
        repo.git(&["-c", "init.defaultBranch=base", "init", "-q"]);
        repo
    }

    fn command(&self, program: &str) -> Command {
        let mut command = Command::new(program);
        command
            .current_dir(&self.dir)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE");
        command
    }

    fn git(&self, args: &[&str]) -> String {
        let output = self.command("git").args(args).output().unwrap();
        assert!(
            output.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap()
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.dir.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn commit(&self, message: &str) {
        self.git(&["add", "-A"]);
        self.git(&[
            "-c",
            "user.name=Version Rule Test",
            "-c",
            "user.email=version-rule@example.invalid",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            message,
        ]);
    }

    fn branch(&self, name: &str) {
        self.git(&["checkout", "-q", "-b", name]);
    }

    fn checkout(&self, name: &str) {
        self.git(&["checkout", "-q", name]);
    }

    fn check(&self, args: &[&str]) -> Output {
        self.command("bash")
            .arg(script())
            .args(args)
            .output()
            .unwrap()
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn script() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("check_version.sh")
}

fn manifest(version: &str) -> String {
    format!(
        "[package]\nname = \"devtools\"\nversion = \"{version}\"\nedition = \"2024\"\n\n\
         [dependencies]\n"
    )
}

const LIB: &str = "pub fn answer() -> u32 {\n    42\n}\n";
const LIB_CHANGED: &str = "pub fn answer() -> u32 {\n    43\n}\n";

/// A repository with devtools at `base_version` on branch `base`,
/// and a checked-out branch `feature` without a commit of its own yet.
fn repo_with_base(test: &str, base_version: &str) -> Repo {
    let repo = Repo::new(test);
    repo.write("README.md", "Repository\n");
    repo.write("devtools/Cargo.toml", &manifest(base_version));
    repo.write("devtools/src/lib.rs", LIB);
    repo.commit("Base");
    repo.branch("feature");
    repo
}

fn status(output: &Output) -> i32 {
    output.status.code().unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// Asserts the exit status, with both streams in the failure message.
fn assert_status(output: &Output, expected: i32, case: &str) {
    assert_eq!(
        status(output),
        expected,
        "{case}: stdout {:?}, stderr {:?}",
        text(&output.stdout),
        text(&output.stderr)
    );
    if expected == 0 {
        assert!(output.stderr.is_empty(), "{case}: {}", text(&output.stderr));
    } else {
        assert!(
            !output.stderr.is_empty(),
            "{case}: no reason on standard error"
        );
    }
}

/// Commits a branch change of the code and the version, and runs the rule against `base`.
fn code_change_with_version(test: &str, base: &str, branch: &str) -> Output {
    let repo = repo_with_base(test, base);
    repo.write("devtools/src/lib.rs", LIB_CHANGED);
    repo.write("devtools/Cargo.toml", &manifest(branch));
    repo.commit("Branch");
    repo.check(&["base"])
}

// Exit status 0: the rule holds.

#[test]
fn wfst_ar_00110_devtools_new_on_the_branch_holds() {
    let repo = Repo::new("new_devtools");
    repo.write("README.md", "Repository\n");
    repo.commit("Base without devtools");
    repo.branch("feature");
    repo.write("devtools/Cargo.toml", &manifest("0.1.0"));
    repo.write("devtools/src/lib.rs", LIB);
    repo.commit("Add devtools");
    let output = repo.check(&["base"]);
    assert_status(&output, 0, "new devtools");
    assert!(text(&output.stdout).contains("new on this branch"));
}

#[test]
fn wfst_ar_00110_no_code_or_manifest_change_holds() {
    for (index, (path, content)) in [
        ("devtools/tests/extra.rs", "#[test]\nfn extra() {}\n"),
        ("devtools/README.md", "# Devtools\n"),
        ("devtools/docs/notes.md", "Notes\n"),
        ("README.md", "Changed repository readme\n"),
    ]
    .iter()
    .enumerate()
    {
        let repo = repo_with_base(&format!("no_code_change_{index}"), "1.2.3");
        repo.write(path, content);
        repo.commit("Branch");
        assert_status(&repo.check(&["base"]), 0, path);
    }
    // A branch without any commit of its own.
    let repo = repo_with_base("no_commit", "1.2.3");
    assert_status(&repo.check(&["base"]), 0, "no commit");
}

#[test]
fn wfst_ar_00110_code_change_with_a_higher_version_holds() {
    for (index, (base, branch)) in [
        ("1.2.3", "1.2.4"),
        ("1.2.3", "1.3.0"),
        ("1.2.3", "2.0.0"),
        ("1.2.9", "1.2.10"),
        ("0.9.9", "0.10.0"),
        ("1.9.0", "1.10.0"),
        ("0.0.0", "0.0.1"),
    ]
    .iter()
    .enumerate()
    {
        let output = code_change_with_version(&format!("higher_{index}"), base, branch);
        assert_status(&output, 0, &format!("{base} to {branch}"));
    }
}

#[test]
fn wfst_ar_00110_new_file_under_src_counts_as_a_code_change() {
    let repo = repo_with_base("new_source_file", "1.2.3");
    repo.write("devtools/src/extra.rs", "pub fn extra() {}\n");
    repo.commit("Branch");
    assert_status(&repo.check(&["base"]), 1, "new file without bump");
    repo.write("devtools/Cargo.toml", &manifest("1.2.4"));
    repo.commit("Bump");
    assert_status(&repo.check(&["base"]), 0, "new file with bump");
}

// Exit status 1: the rule is broken.

#[test]
fn wfst_ar_00110_code_change_with_an_equal_or_lower_version_is_broken() {
    for (index, (base, branch)) in [
        ("1.2.3", "1.2.3"),
        ("1.2.3", "1.2.2"),
        ("1.2.3", "1.1.9"),
        ("1.2.3", "0.9.9"),
        ("1.2.10", "1.2.9"),
        ("2.0.0", "1.99.99"),
    ]
    .iter()
    .enumerate()
    {
        let output = code_change_with_version(&format!("not_higher_{index}"), base, branch);
        assert_status(&output, 1, &format!("{base} to {branch}"));
    }
}

#[test]
fn wfst_ar_00110_code_change_without_a_manifest_change_is_broken() {
    let repo = repo_with_base("code_only", "1.2.3");
    repo.write("devtools/src/lib.rs", LIB_CHANGED);
    repo.commit("Branch");
    let output = repo.check(&["base"]);
    assert_status(&output, 1, "code only");
    assert!(
        text(&output.stderr).contains("1.2.3"),
        "{}",
        text(&output.stderr)
    );
}

#[test]
fn wfst_ar_00110_manifest_change_without_a_version_bump_is_broken() {
    let repo = repo_with_base("manifest_only", "1.2.3");
    repo.write(
        "devtools/Cargo.toml",
        &format!("{}license = \"Apache-2.0\"\n", manifest("1.2.3")),
    );
    repo.commit("Branch");
    assert_status(&repo.check(&["base"]), 1, "manifest only");
}

#[test]
fn wfst_ar_00110_branch_version_that_is_not_major_minor_patch_is_broken() {
    for (index, version) in [
        "1.2",
        "1.2.3-beta",
        "1.2.3+build",
        "v1.2.4",
        "01.2.4",
        "1.2.4.0",
        "",
    ]
    .iter()
    .enumerate()
    {
        let output = code_change_with_version(&format!("bad_branch_{index}"), "1.2.3", version);
        assert_status(&output, 1, version);
    }
}

#[test]
fn wfst_ar_00110_uncommitted_change_counts_too() {
    // The rule compares the base with the working tree that the build checks.
    let repo = repo_with_base("uncommitted", "1.2.3");
    repo.write("devtools/src/lib.rs", LIB_CHANGED);
    assert_status(&repo.check(&["base"]), 1, "uncommitted code change");
}

// Exit status 2: a usage or input error.

#[test]
fn wfst_ar_00110_bad_base_version_is_an_input_error() {
    for (index, version) in ["1.2", "1.2.3-beta", "latest"].iter().enumerate() {
        let output = code_change_with_version(&format!("bad_base_{index}"), version, "9.9.9");
        assert_status(&output, 2, version);
    }
    // A base manifest without a version in [package].
    let repo = Repo::new("base_without_version");
    repo.write("devtools/Cargo.toml", "[package]\nname = \"devtools\"\n");
    repo.write("devtools/src/lib.rs", LIB);
    repo.commit("Base");
    repo.branch("feature");
    repo.write("devtools/Cargo.toml", &manifest("1.0.0"));
    repo.write("devtools/src/lib.rs", LIB_CHANGED);
    repo.commit("Branch");
    assert_status(&repo.check(&["base"]), 2, "base without version");
}

#[test]
fn wfst_ar_00110_missing_or_extra_argument_is_a_usage_error() {
    let repo = repo_with_base("usage", "1.2.3");
    for args in [&[][..], &[""][..], &["base", "extra"][..]] {
        let output = repo.check(args);
        assert_status(&output, 2, &format!("{args:?}"));
        assert!(
            text(&output.stderr).contains("usage"),
            "{}",
            text(&output.stderr)
        );
    }
}

#[test]
fn wfst_ar_00110_base_that_is_not_a_commit_is_an_input_error() {
    let repo = repo_with_base("not_a_commit", "1.2.3");
    repo.write("devtools/src/lib.rs", LIB_CHANGED);
    repo.commit("Branch");
    let tree = repo.git(&["rev-parse", "base^{tree}"]);
    for base in [
        "no-such-branch",
        "origin/master",
        "0123456789abcdef0123456789abcdef01234567",
        tree.trim(),
        "base;touch pwned",
        "$(touch pwned)",
    ] {
        let output = repo.check(&[base]);
        assert_status(&output, 2, base);
    }
    // No argument becomes an option or a command.
    assert!(!repo.dir.join("pwned.txt").exists());
    assert!(!repo.dir.join("pwned").exists());
}

#[test]
fn wfst_ar_00110_base_given_as_commit_hash_or_tag_works() {
    let repo = repo_with_base("hash_base", "1.2.3");
    let hash = repo.git(&["rev-parse", "base"]);
    repo.git(&["tag", "v1.2.3", "base"]);
    repo.write("devtools/src/lib.rs", LIB_CHANGED);
    repo.write("devtools/Cargo.toml", &manifest("1.2.4"));
    repo.commit("Branch");
    assert_status(&repo.check(&[hash.trim()]), 0, "hash");
    assert_status(&repo.check(&["v1.2.3"]), 0, "tag");
}

// Only the version of the [package] table counts.

#[test]
fn wfst_ar_00110_version_lines_outside_package_are_ignored() {
    let with_dependency = |version: &str| {
        format!(
            "[dependencies]\nhelper = {{ version = \"9.9.9\" }}\n\n[package]\nname = \"devtools\"\n\
             version = \"{version}\"\n\n[dev-dependencies.other]\nversion = \"8.8.8\"\n\n\
             [package.metadata.docs]\nversion = \"7.7.7\"\n"
        )
    };
    let repo = Repo::new("outside_package");
    repo.write("devtools/Cargo.toml", &with_dependency("1.2.3"));
    repo.write("devtools/src/lib.rs", LIB);
    repo.commit("Base");
    repo.branch("feature");
    repo.write("devtools/src/lib.rs", LIB_CHANGED);
    repo.commit("Code change");
    // 9.9.9, 8.8.8, and 7.7.7 sit outside [package], so 1.2.3 is the version to beat.
    assert_status(&repo.check(&["base"]), 1, "no bump");
    repo.write("devtools/Cargo.toml", &with_dependency("1.2.4"));
    repo.commit("Bump");
    assert_status(&repo.check(&["base"]), 0, "bump");
    // A dependency version change alone is a manifest change without a bump.
    let repo = Repo::new("dependency_only");
    repo.write("devtools/Cargo.toml", &with_dependency("1.2.3"));
    repo.write("devtools/src/lib.rs", LIB);
    repo.commit("Base");
    repo.branch("feature");
    repo.write(
        "devtools/Cargo.toml",
        &with_dependency("1.2.3").replace("9.9.9", "10.0.0"),
    );
    repo.commit("Dependency");
    assert_status(&repo.check(&["base"]), 1, "dependency only");
}

#[test]
fn wfst_ar_00110_versions_compare_as_numbers_not_text() {
    // 1.10.0 is higher than 1.9.0, though it sorts lower as text.
    assert_status(
        &code_change_with_version("numeric", "1.9.0", "1.10.0"),
        0,
        "numeric",
    );
    assert_status(
        &code_change_with_version("numeric_low", "1.10.0", "1.9.0"),
        1,
        "numeric",
    );
}

/// Commits a base and a branch manifest that hold the given lines, with a code change,
/// and runs the rule.
fn run_with_manifests(test: &str, base: &str, branch: &str) -> Output {
    let repo = Repo::new(test);
    repo.write("devtools/Cargo.toml", base);
    repo.write("devtools/src/lib.rs", LIB);
    repo.commit("Base");
    repo.branch("feature");
    repo.write("devtools/Cargo.toml", branch);
    repo.write("devtools/src/lib.rs", LIB_CHANGED);
    repo.commit("Branch");
    repo.check(&["base"])
}

fn package_with(line: &str) -> String {
    format!("[package]\nname = \"devtools\"\n{line}\n")
}

#[test]
fn wfst_ar_00110_space_around_the_equals_sign_is_read() {
    for (index, (base, branch)) in [
        ("version=\"1.2.3\"", "version   =   \"1.2.4\""),
        ("version = \"1.2.3\"", "version=\"1.2.4\""),
    ]
    .iter()
    .enumerate()
    {
        let output = run_with_manifests(
            &format!("toml_spacing_{index}"),
            &package_with(base),
            &package_with(branch),
        );
        assert_status(&output, 0, branch);
    }
}

/// Regression test for Defect-14:
/// the manifest reader of `check_version.sh` reads a literal string,
/// a comment after the version, and a comment after the `[package]` header.
#[test]
fn wfst_ar_00110_manifest_written_in_other_valid_toml_forms_is_read() {
    let header_comment = |version: &str| {
        format!("[package] # the tool\nname = \"devtools\"\nversion = \"{version}\"\n")
    };
    let cases = [
        (
            "literal string",
            package_with("version = \"1.2.3\""),
            package_with("version = '1.2.4'"),
        ),
        (
            "comment after the value",
            package_with("version = \"1.2.3\""),
            package_with("version = \"1.2.4\" # bumped for Task-1"),
        ),
        (
            "comment after the header",
            header_comment("1.2.3"),
            header_comment("1.2.4"),
        ),
    ];
    let mut wrong = Vec::new();
    for (index, (name, base, branch)) in cases.iter().enumerate() {
        let output = run_with_manifests(&format!("toml_forms_{index}"), base, branch);
        if status(&output) != 0 {
            wrong.push(format!("{name}: {}", text(&output.stderr).trim()));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A pull request build checks out the merge of the branch into the base branch,
/// so changes that only the base branch made do not count as changes of the branch.
#[test]
fn wfst_ar_00110_base_branch_changes_do_not_count_in_the_merge() {
    let repo = repo_with_base("base_moved", "1.2.3");
    repo.write("devtools/README.md", "# Devtools\n");
    repo.commit("Branch without code change");
    repo.checkout("base");
    repo.write("devtools/src/lib.rs", LIB_CHANGED);
    repo.write("devtools/Cargo.toml", &manifest("1.2.4"));
    repo.commit("Base moves on");
    repo.checkout("feature");
    repo.git(&[
        "-c",
        "user.name=Version Rule Test",
        "-c",
        "user.email=version-rule@example.invalid",
        "merge",
        "-q",
        "--no-edit",
        "base",
    ]);
    assert_status(&repo.check(&["base"]), 0, "merge of a moved base");
}

#[test]
fn wfst_ar_00110_lock_file_change_counts_as_a_change() {
    const LOCK: &str = "# synthetic lock file\nversion = 4\n";
    let repo = Repo::new("lock_change");
    repo.write("devtools/Cargo.toml", &manifest("1.2.3"));
    repo.write("devtools/src/lib.rs", LIB);
    repo.write("devtools/Cargo.lock", LOCK);
    repo.commit("Base");
    repo.branch("feature");
    repo.write(
        "devtools/Cargo.lock",
        &format!("{LOCK}\n[[package]]\nname = \"helper\"\n"),
    );
    repo.commit("Lock file change");
    assert_status(&repo.check(&["base"]), 1, "lock change without bump");
    repo.write("devtools/Cargo.toml", &manifest("1.2.4"));
    repo.commit("Bump");
    assert_status(&repo.check(&["base"]), 0, "lock change with bump");
    // A lock file that is new on the branch is a change too.
    let repo = repo_with_base("lock_new", "1.2.3");
    repo.write("devtools/Cargo.lock", LOCK);
    repo.commit("New lock file");
    assert_status(&repo.check(&["base"]), 1, "new lock file without bump");
}

#[test]
fn wfst_ar_00110_base_starting_with_a_dash_is_refused_before_git_runs() {
    let repo = repo_with_base("dash_base", "1.2.3");
    repo.write("devtools/src/lib.rs", LIB_CHANGED);
    repo.commit("Branch");
    // A `git` first on the search path records every call it gets.
    let fake_bin = repo.dir.join("fake-bin");
    fs::create_dir_all(&fake_bin).unwrap();
    let calls = repo.dir.join("git-calls.txt");
    let fake_git = fake_bin.join("git");
    fs::write(
        &fake_git,
        format!(
            "#!/usr/bin/env bash\necho \"$*\" >> '{}'\nexit 1\n",
            calls.display()
        ),
    )
    .unwrap();
    fs::set_permissions(
        &fake_git,
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .unwrap();
    let path = format!(
        "{}:{}",
        fake_bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    for base in ["-x", "-h", "--help", "--output=pwned.txt", "-", "--"] {
        let output = repo
            .command("bash")
            .arg(script())
            .arg(base)
            .env("PATH", &path)
            .output()
            .unwrap();
        assert_status(&output, 2, base);
        assert!(
            text(&output.stderr).contains("starts with -"),
            "{base}: {}",
            text(&output.stderr)
        );
    }
    assert!(
        !calls.exists(),
        "git ran: {}",
        fs::read_to_string(&calls).unwrap_or_default()
    );
    assert!(!repo.dir.join("pwned.txt").exists());
    // The fake git is on the path: a valid base reaches it, which shows the check works.
    let output = repo
        .command("bash")
        .arg(script())
        .arg("base")
        .env("PATH", &path)
        .output()
        .unwrap();
    assert_eq!(status(&output), 2, "{}", text(&output.stderr));
    assert!(calls.exists());
}
