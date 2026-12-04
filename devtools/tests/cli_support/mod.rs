//! Shared helpers of the command line tests.
//!
//! Each test binary uses only some helpers, so unused ones must not fail the build.
#![allow(dead_code)]

use std::cell::Cell;
use std::ffi::OsString;
use std::fs::{self, DirBuilder, File};
use std::io::{self, Read};
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use devtools::cli::{Outcome, run};
use devtools::files::{REPORT_FILE, STATE_FILE};
use devtools::plan::Plan;
use devtools::{report, store};

/// The fixed date that the in-process tests pass as today.
pub const TODAY: &str = "2026-11-30";

/// The parent of every test directory: the temporary directory of the build,
/// which Cargo creates in the target directory of the user who runs the tests, DD-015.
pub const TEST_DIR_PARENT: &str = env!("CARGO_TARGET_TMPDIR");

/// Creates a fresh test directory and returns its path, WFST-AR-00153 to WFST-AR-00156.
/// The name holds the prefix, the test name, and 128 random bits,
/// so no other local user can create the path before the test does.
/// Every test that writes files works only inside a directory from this function.
pub fn create_test_dir(prefix: &str, test: &str) -> PathBuf {
    let path = Path::new(TEST_DIR_PARENT).join(format!("{prefix}-{test}-{}", random_hex()));
    create_test_dir_at(&path);
    path
}

/// Creates the test directory at a given path, or panics before the test writes any file.
pub fn create_test_dir_at(path: &Path) {
    if let Err(error) = create_private_dir(path) {
        panic!("test directory {}: {error}", path.display());
    }
}

/// Creates one directory that only its owner can access.
/// The creation is not recursive and fails with `AlreadyExists`
/// when any entry, a symbolic link included, holds the path, WFST-AR-00154.
pub fn create_private_dir(path: &Path) -> io::Result<()> {
    // The umask can only clear mode bits, so the directory never grants more than 0o700.
    DirBuilder::new().mode(0o700).create(path)
}

/// 128 random bits from the kernel, as 32 lowercase hexadecimal digits.
/// The kernel source keeps the tests free of a new dependency.
fn random_hex() -> String {
    let mut bytes = [0_u8; 16];
    File::open("/dev/urandom")
        .and_then(|mut source| source.read_exact(&mut bytes))
        .expect("random bytes for the test directory name");
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// A fresh application directory with `docs`, in a test directory of `create_test_dir`.
/// The directory is removed on drop.
pub struct App {
    pub root: PathBuf,
    requests: Cell<u32>,
}

impl App {
    pub fn new(test: &str) -> Self {
        let app = Self::bare(test);
        fs::create_dir_all(app.docs()).unwrap();
        app
    }

    /// The test directory without an application directory.
    pub fn bare(test: &str) -> Self {
        let root = create_test_dir("devtools-cli", test);
        Self {
            root,
            requests: Cell::new(0),
        }
    }

    pub fn path(&self) -> PathBuf {
        self.root.join("app")
    }

    pub fn docs(&self) -> PathBuf {
        self.path().join("docs")
    }

    pub fn state(&self) -> PathBuf {
        self.docs().join(STATE_FILE)
    }

    pub fn report(&self) -> PathBuf {
        self.docs().join(REPORT_FILE)
    }

    pub fn app_arg(&self) -> String {
        self.path().display().to_string()
    }

    /// Runs a command with `--app` appended.
    /// A state-changing command without `--by` gets `--by planner`,
    /// so tests that do not test the caller stay short.
    /// The command words decide, not `--request`,
    /// so a read-only command never gets `--by`.
    pub fn run(&self, args: &[&str]) -> Outcome {
        let mut all: Vec<OsString> = args.iter().map(OsString::from).collect();
        let words: Vec<&str> = args
            .iter()
            .copied()
            .take_while(|arg| !arg.starts_with("--"))
            .collect();
        if CHANGE_COMMANDS.contains(&words.join(" ").as_str()) && !args.contains(&"--by") {
            all.push("--by".into());
            all.push("planner".into());
        }
        all.push("--app".into());
        all.push(self.path().into_os_string());
        run(&all, TODAY)
    }

    /// Runs a command that must be accepted, and returns its standard output.
    pub fn ok(&self, args: &[&str]) -> String {
        let outcome = self.run(args);
        assert_eq!(outcome.exit, 0, "{args:?} failed: {}", outcome.stderr);
        assert!(outcome.stderr.is_empty(), "{}", outcome.stderr);
        outcome.stdout
    }

    /// Runs a command that must be refused with exit status 4 and the given status code,
    /// and checks that the refusal changed neither file.
    pub fn refused(&self, args: &[&str], status: u16) -> Outcome {
        let state = fs::read(self.state()).ok();
        let report_text = fs::read(self.report()).ok();
        let outcome = self.run(args);
        assert_refusal(&outcome, status, args);
        assert_eq!(
            fs::read(self.state()).ok(),
            state,
            "state changed by {args:?}"
        );
        assert_eq!(
            fs::read(self.report()).ok(),
            report_text,
            "report changed by {args:?}"
        );
        outcome
    }

    pub fn state_text(&self) -> String {
        fs::read_to_string(self.state()).unwrap()
    }

    pub fn plan(&self) -> Plan {
        store::read(&self.state_text()).unwrap()
    }

    /// Asserts that the status report matches the saved state, WFST-AR-00014.
    pub fn assert_report_current(&self) {
        let expected = report::write(&self.plan());
        assert_eq!(fs::read_to_string(self.report()).unwrap(), expected);
    }

    /// Every entry below the test directory, relative and sorted.
    pub fn tree(&self) -> Vec<String> {
        tree(&self.root)
    }
}

impl Drop for App {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

pub fn tree(dir: &Path) -> Vec<String> {
    fn walk(base: &Path, dir: &Path, out: &mut Vec<String>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries {
            let path = entry.unwrap().path();
            out.push(path.strip_prefix(base).unwrap().display().to_string());
            if fs::symlink_metadata(&path).unwrap().is_dir() {
                walk(base, &path, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out);
    out.sort();
    out
}

/// The reason phrase of each status code of WFST-AR-00117.
pub fn reason_phrase(status: u16) -> &'static str {
    match status {
        202 => "Accepted",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        409 => "Conflict",
        422 => "Unprocessable Content",
        500 => "Internal Server Error",
        other => panic!("no reason phrase for {other}"),
    }
}

/// Checks a refusal: exit status 4, nothing on standard output,
/// and a first line of standard error with the status code, its phrase, and a reason,
/// WFST-AR-00004, WFST-AR-00008, WFST-AR-00050, and WFST-AR-00117.
pub fn assert_refusal(outcome: &Outcome, status: u16, context: impl std::fmt::Debug) {
    let expected_exit = if status >= 500 { 5 } else { 4 };
    let prefix = format!("{status} {}: ", reason_phrase(status));
    assert!(
        outcome.stderr.starts_with(&prefix),
        "{context:?}: expected '{prefix}', got {:?}",
        outcome.stderr
    );
    assert_eq!(
        outcome.exit, expected_exit,
        "{context:?}: {}",
        outcome.stderr
    );
    assert!(outcome.stdout.is_empty(), "{context:?}: {}", outcome.stdout);
    let first = outcome.stderr.lines().next().unwrap_or_default();
    assert!(first.len() > prefix.len(), "{context:?}: no reason given");
    assert!(outcome.stderr.ends_with('\n'));
}

/// Adds Req-1 (approved), Story-1 in Inc-1, and Task-1, and records the plan approval.
pub fn approved_plan(app: &App) {
    app.ok(&[
        "req",
        "status",
        "--id",
        "Req-1",
        "--status",
        "draft",
        "--request",
        "Setup-0",
    ]);
    app.ok(&[
        "req",
        "status",
        "--id",
        "Req-1",
        "--status",
        "approved",
        "--request",
        "Setup-1",
    ]);
    app.ok(&[
        "story",
        "add",
        "--id",
        "Story-1",
        "--increment",
        "Inc-1",
        "--request",
        "Setup-2",
    ]);
    app.ok(&[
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
        "--request",
        "Setup-3",
    ]);
    app.ok(&[
        "answer",
        "record",
        "--item",
        "plan",
        "--agent",
        "orchestrator",
        "--question",
        "Approve the plan?",
        "--answer",
        "Yes.",
        "--approves-plan",
        "--request",
        "Setup-4",
    ]);
}

impl App {
    /// Runs a state-changing command that must be accepted, with a new request ID.
    pub fn change(&self, args: &[&str]) -> String {
        let next = self.requests.get() + 1;
        self.requests.set(next);
        let request = format!("Auto-{next}");
        let mut all = args.to_vec();
        all.extend(["--request", request.as_str()]);
        self.ok(&all)
    }
}

/// The state-changing commands of WFST-AR-00093.
pub const CHANGE_COMMANDS: [&str; 16] = [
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

/// The failure message of an exit status 2 test that cannot cause the failed write.
/// The message names the cause and offers no filter that leaves the test out,
/// WFST-AR-00174 and DD-017.
pub const SYNC_CANNOT_FAIL: &str = "not proven: this process bypasses directory permissions, \
     for example as uid 0, so the directory sync cannot fail; \
     run the tests as a user other than uid 0";

/// Whether this process can still list the `docs` directory of `app`.
pub fn docs_still_readable(app: &App) -> bool {
    fs::read_dir(app.docs()).is_ok()
}

/// Fails the test when the `docs` directory stayed readable after its read permission
/// was removed, because then the directory sync cannot fail, WFST-AR-00164.
pub fn assert_sync_can_fail(docs_still_readable: bool) {
    assert!(!docs_still_readable, "{SYNC_CANNOT_FAIL}");
}

/// Waits until this process holds at least `count` open handles on `path`,
/// read from `/proc/self/fd`, which Linux provides (GEDT-AR-00049).
/// Panics after ten seconds, so a broken signal fails the test instead of hanging it.
pub fn wait_for_open_handles(path: &Path, count: usize) {
    let target = fs::canonicalize(path).unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let open = fs::read_dir("/proc/self/fd")
            .unwrap()
            .filter_map(Result::ok)
            .filter(|entry| fs::read_link(entry.path()).is_ok_and(|link| link == target))
            .count();
        if open >= count {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "the command never opened {}",
            target.display()
        );
        thread::sleep(Duration::from_millis(5));
    }
}

/// Runs the change `args`, which hold `--request` and `--by`,
/// while the `docs` directory loses its read permission,
/// between the lock wait and the save.
/// The command opened the directory for its lock before the permission change,
/// so the state file is saved,
/// and only the final directory sync, which opens the directory again, fails,
/// WFST-AR-00162.
/// The command waits on the lock this test holds,
/// and the test changes the permission only once the command holds its own handle
/// on the directory, which it opens just before the lock wait.
/// The permission is restored before any failure surfaces, so the test directory stays
/// removable; then the test fails when the sync could not fail, WFST-AR-00164.
pub fn run_with_failed_sync(app: &App, args: &[&str]) -> Outcome {
    let holder = devtools::files::Workspace::for_change(&app.path()).unwrap();
    let mut args: Vec<OsString> = args.iter().map(OsString::from).collect();
    args.extend(["--app".into(), app.path().into_os_string()]);
    let command = thread::spawn(move || run(&args, TODAY));
    wait_for_open_handles(&app.docs(), 2);
    fs::set_permissions(app.docs(), fs::Permissions::from_mode(0o300)).unwrap();
    let readable = docs_still_readable(app);
    drop(holder);
    let joined = command.join();
    fs::set_permissions(app.docs(), fs::Permissions::from_mode(0o755)).unwrap();
    let outcome = joined.unwrap();
    assert_sync_can_fail(readable);
    outcome
}
