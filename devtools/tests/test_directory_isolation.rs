//! Independent tester checks of the private test directories.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`: WFST-TR-00153 to WFST-TR-00156.
//! Each test name starts with the requirement ID it verifies.
//! All data is synthetic.

mod cli_support;

use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
use std::panic;
use std::path::{Path, PathBuf};

use cli_support::{App, TEST_DIR_PARENT, create_private_dir, create_test_dir, create_test_dir_at};

/// The constructors that create a test directory through `create_test_dir`.
const DIRECTORY_SOURCES: [&str; 5] = [
    "App::new(",
    "App::bare(",
    "TestDir::new(",
    "Repo::new(",
    "create_test_dir(",
];

/// Calls that write to the file system.
const WRITE_CALLS: [&str; 8] = [
    "fs::write(",
    "create_dir(",
    "create_dir_all(",
    "File::create(",
    "OpenOptions::new(",
    "symlink(",
    "set_permissions(",
    "mkfifo",
];

fn rust_files(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files.extend(rust_files(&path));
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
    files.sort();
    files
}

fn crate_dir() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// The effective user ID of this process, from the kernel process status.
fn effective_uid() -> u32 {
    let status = fs::read_to_string("/proc/self/status").unwrap();
    let line = status
        .lines()
        .find(|line| line.starts_with("Uid:"))
        .unwrap();
    line.split_whitespace().nth(2).unwrap().parse().unwrap()
}

fn mode(path: &Path) -> u32 {
    fs::symlink_metadata(path).unwrap().permissions().mode() & 0o7777
}

/// Each integration test file that writes files also creates a test directory through
/// the shared helper, and each local directory constructor calls the helper.
#[test]
fn wfst_tr_00153_every_writing_test_file_uses_a_created_test_directory() {
    let helper = crate_dir().join("tests").join("cli_support").join("mod.rs");
    for path in rust_files(&crate_dir().join("tests")) {
        if path == helper {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap();
        let writes = WRITE_CALLS.iter().any(|call| text.contains(call));
        if writes {
            assert!(
                DIRECTORY_SOURCES.iter().any(|source| text.contains(source)),
                "{} writes files without a created test directory",
                path.display()
            );
        }
        for constructor in ["struct TestDir", "struct Repo"] {
            if text.contains(constructor) {
                assert!(
                    text.contains("cli_support::create_test_dir("),
                    "{} defines {constructor} without create_test_dir",
                    path.display()
                );
            }
        }
    }
}

/// No unit test module in `src` writes files, so no unit test needs a test directory.
#[test]
fn wfst_tr_00153_unit_tests_in_src_write_no_files() {
    for path in rust_files(&crate_dir().join("src")) {
        let text = fs::read_to_string(&path).unwrap();
        let Some(start) = text.find("#[cfg(test)]") else {
            continue;
        };
        let tests = &text[start..];
        for call in WRITE_CALLS {
            assert!(
                !tests.contains(call),
                "{} unit tests call {call}",
                path.display()
            );
        }
    }
}

/// No test source names a fixed absolute path for writing, such as the shared `/tmp`.
#[test]
fn wfst_tr_00153_no_test_source_names_the_shared_tmp_directory() {
    let shared = ["\"/", "tmp"].concat();
    for path in rust_files(&crate_dir().join("tests")) {
        let text = fs::read_to_string(&path).unwrap();
        assert!(!text.contains(&shared), "{} names {shared}", path.display());
    }
}

/// A command run against the test directory leaves nothing outside the directory
/// next to it in the parent.
#[test]
fn wfst_tr_00153_command_creates_nothing_beside_the_test_directory() {
    let app = App::new("isolation_beside");
    let beside_before: BTreeSet<String> = fs::read_dir(TEST_DIR_PARENT)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.contains("isolation_beside"))
        .collect();
    assert_eq!(beside_before.len(), 1, "{beside_before:?}");
    app.ok(&[
        "story",
        "add",
        "--id",
        "Story-1",
        "--increment",
        "MVP",
        "--request",
        "Request-1",
    ]);
    let beside_after: BTreeSet<String> = fs::read_dir(TEST_DIR_PARENT)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.contains("isolation_beside"))
        .collect();
    assert_eq!(beside_after, beside_before);
    assert!(app.tree().iter().all(|entry| entry.starts_with("app")));
}

#[test]
fn wfst_tr_00154_existing_regular_file_fails_and_stays_unchanged() {
    let app = App::bare("isolation_existing_file");
    let existing = app.root.join("existing");
    fs::write(&existing, "synthetic\n").unwrap();
    let error = create_private_dir(&existing).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::AlreadyExists);
    assert_eq!(fs::read_to_string(&existing).unwrap(), "synthetic\n");
    assert_eq!(app.tree(), ["existing"]);
}

#[test]
fn wfst_tr_00154_dangling_symbolic_link_fails_without_creating_its_target() {
    let app = App::bare("isolation_dangling_link");
    let target = app.root.join("target");
    let link = app.root.join("link");
    symlink(&target, &link).unwrap();
    let error = create_private_dir(&link).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::AlreadyExists);
    assert!(fs::symlink_metadata(&target).is_err());
    assert_eq!(app.tree(), ["link"]);
}

/// The helper panics, so the test fails, and the existing directory keeps its mode
/// and content.
#[test]
fn wfst_tr_00154_helper_fails_the_test_and_leaves_existing_directory_unchanged() {
    let app = App::bare("isolation_existing_helper");
    let existing = app.root.join("existing");
    fs::create_dir(&existing).unwrap();
    fs::set_permissions(&existing, fs::Permissions::from_mode(0o750)).unwrap();
    let before = app.tree();
    let result = panic::catch_unwind(|| create_test_dir_at(&existing));
    assert!(result.is_err());
    assert_eq!(app.tree(), before);
    assert_eq!(mode(&existing), 0o750);
}

#[test]
fn wfst_tr_00155_test_directory_belongs_to_the_user_who_runs_the_tests() {
    let app = App::new("isolation_owner");
    let metadata = fs::metadata(&app.root).unwrap();
    assert_eq!(metadata.uid(), effective_uid());
    assert_eq!(mode(&app.root), 0o700);
    assert!(metadata.is_dir());
}

/// The mode stays owner-only after the test writes into the directory.
#[test]
fn wfst_tr_00155_access_stays_owner_only_after_writes() {
    let app = App::new("isolation_mode_after");
    app.ok(&[
        "story",
        "add",
        "--id",
        "Story-1",
        "--increment",
        "MVP",
        "--request",
        "Request-1",
    ]);
    assert_eq!(mode(&app.root), 0o700);
}

/// 64 requests with the same prefix and test name give 64 distinct paths.
#[test]
fn wfst_tr_00156_same_test_name_never_gives_the_same_path() {
    let paths: Vec<PathBuf> = (0..64)
        .map(|_| create_test_dir("devtools-isolation", "repeat"))
        .collect();
    let distinct: BTreeSet<&PathBuf> = paths.iter().collect();
    assert_eq!(distinct.len(), paths.len());
    for path in &paths {
        fs::remove_dir(path).unwrap();
    }
}

/// The parent is not the shared temporary directory, and no ancestor lets other users
/// create or rename entries.
#[test]
fn wfst_tr_00156_no_ancestor_lets_other_users_create_the_path() {
    let parent = Path::new(TEST_DIR_PARENT);
    assert!(parent.is_absolute());
    if let Some(shared) = std::env::var_os("TMPDIR") {
        assert!(
            !parent.starts_with(Path::new(&shared)),
            "{}",
            parent.display()
        );
    }
    assert!(
        !parent.starts_with(Path::new("/").join("tmp")),
        "{}",
        parent.display()
    );
    assert!(
        !parent.starts_with(Path::new("/var").join("tmp")),
        "{}",
        parent.display()
    );
    let uid = effective_uid();
    for ancestor in parent.ancestors() {
        let metadata = fs::metadata(ancestor).unwrap();
        // A user namespace can show system directories with the overflow user ID,
        // so only the write bits decide: a directory of another owner grants no group
        // or other write access, and no directory grants other write access,
        // unless the sticky bit stops renames of entries of other users.
        let sticky = metadata.mode() & 0o1000 != 0;
        let other_writable = metadata.mode() & 0o002 != 0;
        let group_writable = metadata.mode() & 0o020 != 0;
        assert!(!other_writable || sticky, "{}", ancestor.display());
        if metadata.uid() != uid {
            assert!(!group_writable || sticky, "{}", ancestor.display());
        }
    }
}
