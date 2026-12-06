//! Private test directories of the automated tests.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`: WFST-TR-00153 to WFST-TR-00156.
//! Design: DD-015 in `devtools/docs/DESIGN.md`.
//! Each test name starts with the requirement ID it verifies.
//! All data is synthetic.

mod cli_support;

use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
use std::path::{Path, PathBuf};

use cli_support::{App, TEST_DIR_PARENT, create_private_dir, create_test_dir};

/// Every `.rs` file below a directory of the crate.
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
    files
}

/// Every test source of the crate: the integration tests and the unit tests in `src`.
fn test_sources() -> Vec<(PathBuf, String)> {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = rust_files(&crate_dir.join("tests"));
    files.extend(rust_files(&crate_dir.join("src")));
    assert!(files.len() > 10, "{files:?}");
    files
        .into_iter()
        .map(|path| {
            let text = fs::read_to_string(&path).unwrap();
            (path, text)
        })
        .collect()
}

fn mode(path: &Path) -> u32 {
    fs::symlink_metadata(path).unwrap().permissions().mode() & 0o7777
}

#[test]
fn wfst_tr_00153_tool_writes_only_inside_the_created_test_directory() {
    let app = App::new("private_writes");
    assert!(
        app.root.starts_with(TEST_DIR_PARENT),
        "{}",
        app.root.display()
    );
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
    let written: Vec<String> = app.tree();
    assert_eq!(
        written,
        [
            "app",
            "app/docs",
            "app/docs/PLAN_STATE.txt",
            "app/docs/PLAN_STATUS.md",
        ]
    );
}

/// Inspection evidence in test form: no test source builds a path under the shared
/// temporary directory, and only the shared helper names the build temporary directory.
/// The search words are split, so this file does not match itself.
#[test]
fn wfst_tr_00153_every_test_directory_comes_from_the_shared_helper() {
    let shared_temp = ["temp", "_dir("].concat();
    let build_temp = ["CARGO_TARGET", "_TMPDIR"].concat();
    let helper = Path::new("tests").join("cli_support").join("mod.rs");
    for (path, text) in test_sources() {
        assert!(
            !text.contains(&shared_temp),
            "{} names {shared_temp}",
            path.display()
        );
        if !path.ends_with(&helper) {
            assert!(
                !text.contains(&build_temp),
                "{} names {build_temp}",
                path.display()
            );
        }
    }
}

#[test]
fn wfst_tr_00154_existing_directory_fails_before_any_write() {
    let app = App::bare("existing_directory");
    let existing = app.root.join("existing");
    fs::create_dir(&existing).unwrap();
    fs::write(existing.join("marker.txt"), "synthetic\n").unwrap();
    let before = app.tree();
    let error = create_private_dir(&existing).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::AlreadyExists);
    assert_eq!(app.tree(), before);
}

#[test]
fn wfst_tr_00154_symbolic_link_at_the_path_fails_before_any_write() {
    let app = App::bare("existing_link");
    let target = app.root.join("target");
    fs::create_dir(&target).unwrap();
    let link = app.root.join("link");
    symlink(&target, &link).unwrap();
    let before = app.tree();
    let error = create_private_dir(&link).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::AlreadyExists);
    assert_eq!(app.tree(), before);
    assert_eq!(mode(&target) & 0o700, 0o700);
}

#[test]
#[should_panic(expected = "test directory")]
fn wfst_tr_00154_test_directory_helper_panics_on_an_existing_directory() {
    let app = App::bare("existing_helper");
    let existing = app.root.join("existing");
    fs::create_dir(&existing).unwrap();
    cli_support::create_test_dir_at(&existing);
}

#[test]
fn wfst_tr_00155_test_directory_grants_access_only_to_the_owner() {
    let app = App::new("owner_only");
    assert_eq!(mode(&app.root), 0o700);
    let direct = create_test_dir("devtools-direct", "owner_only");
    assert_eq!(mode(&direct), 0o700);
    fs::remove_dir(&direct).unwrap();
}

#[test]
fn wfst_tr_00156_test_directory_name_is_unpredictable() {
    let first = create_test_dir("devtools-name", "same_test");
    let second = create_test_dir("devtools-name", "same_test");
    assert_ne!(first, second);
    for path in [&first, &second] {
        assert_eq!(path.parent().unwrap(), Path::new(TEST_DIR_PARENT));
        let name = path.file_name().unwrap().to_str().unwrap();
        let random = name.strip_prefix("devtools-name-same_test-").unwrap();
        assert_eq!(random.len(), 32, "{name}");
        assert!(
            random.bytes().all(|byte| byte.is_ascii_hexdigit()),
            "{name}"
        );
        fs::remove_dir(path).unwrap();
    }
}

#[test]
fn wfst_tr_00156_test_directory_parent_is_the_build_temporary_directory() {
    let parent = Path::new(TEST_DIR_PARENT);
    assert!(parent.is_absolute(), "{}", parent.display());
    let app = App::new("build_parent");
    assert_eq!(app.root.parent().unwrap(), parent);
    // The parent belongs to the user who runs the tests, unlike the shared temporary directory.
    let owner = fs::metadata(parent).unwrap().uid();
    assert_eq!(owner, fs::metadata(&app.root).unwrap().uid());
}
