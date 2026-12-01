//! Reading and writing the state file and the status report of one application.
//!
//! Design decisions in `devtools/docs/DESIGN.md`:
//! DD-007 for the temporary files and renames, DD-008 for the lock,
//! and DD-009 for the refusal of symbolic links.
//! The tool writes only fixed file names inside `<app>/docs`, WFST-AR-00089,
//! and reads only those and the import file that an `import` command names,
//! WFST-AR-00090.

use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Read, Write};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use crate::plan::Plan;
use crate::report;
use crate::store::{self, FormatError};

/// `O_NONBLOCK` on x86_64 Linux, the only supported platform, GEDT-AR-00049.
/// The standard library names no such constant,
/// and the crate takes no dependency, DD-001.
/// On a regular file or a directory the flag has no effect.
const O_NONBLOCK: i32 = 0o4000;

pub const STATE_FILE: &str = "PLAN_STATE.txt";
pub const REPORT_FILE: &str = "PLAN_STATUS.md";

#[derive(Debug)]
pub enum StoreError {
    /// `<app>/docs` is missing or is not a directory, WFST-AR-00042.
    NoDocsDirectory(PathBuf),
    /// A file the caller named does not exist.
    MissingFile(PathBuf),
    /// A state file or import file larger than `MAX_FILE_BYTES`.
    TooLarge(PathBuf),
    /// A path the tool uses is a symbolic link, DD-009.
    SymbolicLink(PathBuf),
    /// A path the tool uses exists but is not a regular file, for example a FIFO,
    /// which would block a read forever while the lock is held.
    NotRegularFile(PathBuf),
    /// The `docs` directory was replaced after the workspace opened, DD-009.
    DocsReplaced(PathBuf),
    Io {
        action: &'static str,
        path: PathBuf,
        source: io::Error,
    },
    Format(FormatError),
    /// A migration input that cannot be read,
    /// named as the import file, not the state file.
    ImportFormat(FormatError),
    /// The new state file is in place, and the state change is complete,
    /// but renaming the status report or syncing the directory failed afterwards.
    StateSavedReportFailed(Box<StoreError>),
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoDocsDirectory(path) => {
                write!(f, "{} is not a directory", escaped(path))
            }
            Self::MissingFile(path) => write!(f, "{} does not exist", escaped(path)),
            Self::TooLarge(path) => write!(
                f,
                "{} is larger than {MAX_FILE_BYTES} bytes, the limit the tool reads",
                escaped(path)
            ),
            Self::SymbolicLink(path) => write!(
                f,
                "{} is a symbolic link; the tool does not follow links",
                escaped(path)
            ),
            Self::NotRegularFile(path) => {
                write!(f, "{} is not a regular file", escaped(path))
            }
            Self::DocsReplaced(path) => write!(
                f,
                "{} was replaced while the command ran; nothing was written",
                escaped(path)
            ),
            Self::Io {
                action,
                path,
                source,
            } => write!(f, "cannot {action} {}: {source}", escaped(path)),
            Self::Format(error) => error.fmt(f),
            Self::ImportFormat(error) => {
                write!(f, "import file line {}: {}", error.line, error.problem)
            }
            Self::StateSavedReportFailed(error) => write!(
                f,
                "the state was saved, but the status report or the directory sync failed: {error}"
            ),
        }
    }
}

impl std::error::Error for StoreError {}

/// A path as a refusal message shows it, with control characters escaped,
/// so that a path cannot add a line to standard error, WFST-AR-00098.
fn escaped(path: &Path) -> String {
    crate::id::escape_hidden(&path.display().to_string())
}

fn io_error(action: &'static str, path: &Path) -> impl FnOnce(io::Error) -> StoreError {
    let path = path.to_path_buf();
    move |source| StoreError::Io {
        action,
        path,
        source,
    }
}

/// Refuses a path that is a symbolic link, DD-009.
/// Returns the metadata of the path, or None when the path does not exist.
fn refuse_link(path: &Path) -> Result<Option<fs::Metadata>, StoreError> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() => {
            Err(StoreError::SymbolicLink(path.to_path_buf()))
        }
        Ok(metadata) => Ok(Some(metadata)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(io_error("inspect", path)(error)),
    }
}

/// Refuses a link or anything that exists but is not a regular file.
fn refuse_unless_regular(path: &Path) -> Result<Option<fs::Metadata>, StoreError> {
    match refuse_link(path)? {
        Some(metadata) if !metadata.is_file() => {
            Err(StoreError::NotRegularFile(path.to_path_buf()))
        }
        inspected => Ok(inspected),
    }
}

fn same_file(a: &fs::Metadata, b: &fs::Metadata) -> bool {
    a.dev() == b.dev() && a.ino() == b.ino()
}

/// Opens a path that was inspected,
/// and confirms that the opened file is the inspected file.
/// A link swapped in between the inspection and the open is refused, DD-009.
/// The open never blocks: a FIFO swapped in after the inspection opens at once,
/// and the device and inode check below then refuses it, so a hung open cannot keep
/// the lock held, WFST-AR-00092.
fn open_checked(path: &Path, inspected: &fs::Metadata) -> Result<File, StoreError> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(O_NONBLOCK)
        .open(path)
        .map_err(io_error("open", path))?;
    let opened = file.metadata().map_err(io_error("inspect", path))?;
    if !same_file(&opened, inspected) {
        return Err(StoreError::SymbolicLink(path.to_path_buf()));
    }
    Ok(file)
}

/// Largest state file or import file the tool reads, 10 MB.
/// A plan of thousands of tasks stays far below it,
/// so a larger file is a wrong file, for example a disk image named by mistake.
pub const MAX_FILE_BYTES: u64 = 10 * 1024 * 1024;

/// Reads a whole file, refusing it when it is larger than `MAX_FILE_BYTES`.
/// The size is checked before the first byte is read, WFST-AR-00095 and WFST-FR-00190.
/// The read itself also stops one byte past the limit,
/// so a file that grows after its size was checked cannot fill the memory.
fn read_limited(file: File, path: &Path, inspected: &fs::Metadata) -> Result<Vec<u8>, StoreError> {
    if inspected.len() > MAX_FILE_BYTES {
        return Err(StoreError::TooLarge(path.to_path_buf()));
    }
    let mut bytes = Vec::new();
    file.take(MAX_FILE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(io_error("read", path))?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err(StoreError::TooLarge(path.to_path_buf()));
    }
    Ok(bytes)
}

/// Turns the bytes of a state file into text,
/// naming the first line that is not valid UTF-8, WFST-AR-00023.
fn state_text(bytes: Vec<u8>) -> Result<String, FormatError> {
    String::from_utf8(bytes).map_err(|error| {
        let valid = &error.as_bytes()[..error.utf8_error().valid_up_to()];
        FormatError {
            line: valid.iter().filter(|byte| **byte == b'\n').count() + 1,
            problem: "the line is not valid UTF-8".to_owned(),
        }
    })
}

/// A temporary file, written and synced, that waits to replace its target.
struct Staged {
    temporary: PathBuf,
    target: PathBuf,
}

/// The `docs` directory of one application.
/// A workspace opened for a change holds an exclusive lock until it is dropped.
pub struct Workspace {
    docs: PathBuf,
    /// Held for its lock, and to detect a replaced `docs` directory.
    /// The operating system releases the lock when the process ends,
    /// so a crashed command never leaves a stale lock behind, DD-008.
    lock: Option<File>,
}

impl Workspace {
    fn docs_of(app: &Path) -> Result<(PathBuf, fs::Metadata), StoreError> {
        let docs = app.join("docs");
        let metadata = match refuse_link(&docs)? {
            Some(metadata) if metadata.is_dir() => metadata,
            _ => return Err(StoreError::NoDocsDirectory(docs)),
        };
        Self::refuse_unusable_files(&docs)?;
        Ok((docs, metadata))
    }

    /// Every command refuses a state file or status report that is a link,
    /// or that is not a regular file, before it reads or writes anything,
    /// WFST-AR-00039 and WFST-AR-00046.
    fn refuse_unusable_files(docs: &Path) -> Result<(), StoreError> {
        refuse_unless_regular(&docs.join(STATE_FILE))?;
        refuse_unless_regular(&docs.join(REPORT_FILE))?;
        Ok(())
    }

    /// Opens the workspace for reading; reads need no lock,
    /// because every write replaces the files atomically.
    pub fn for_reading(app: &Path) -> Result<Self, StoreError> {
        Ok(Self {
            docs: Self::docs_of(app)?.0,
            lock: None,
        })
    }

    /// Opens the workspace for a change and waits for any other change to finish.
    pub fn for_change(app: &Path) -> Result<Self, StoreError> {
        let (docs, inspected) = Self::docs_of(app)?;
        let lock = open_checked(&docs, &inspected)?;
        lock.lock().map_err(io_error("lock", &docs))?;
        Ok(Self {
            docs,
            lock: Some(lock),
        })
    }

    pub fn state_path(&self) -> PathBuf {
        self.docs.join(STATE_FILE)
    }

    pub fn report_path(&self) -> PathBuf {
        self.docs.join(REPORT_FILE)
    }

    /// Loads the plan; a missing state file is an empty plan.
    pub fn load(&self) -> Result<Plan, StoreError> {
        let path = self.state_path();
        let Some(inspected) = refuse_unless_regular(&path)? else {
            return Ok(Plan::default());
        };
        let file = open_checked(&path, &inspected)?;
        let bytes = read_limited(file, &path, &inspected)?;
        let text = state_text(bytes).map_err(StoreError::Format)?;
        store::read(&text).map_err(StoreError::Format)
    }

    /// Refuses a `docs` path that no longer names the locked directory,
    /// so that no write follows a directory swapped in after the workspace opened.
    /// A swap between this check and a rename stays possible,
    /// because the standard library has no rename relative to a directory handle;
    /// DD-009 records this.
    fn refuse_replaced_docs(&self, locked: &File) -> Result<(), StoreError> {
        let locked = locked.metadata().map_err(io_error("inspect", &self.docs))?;
        match refuse_link(&self.docs)? {
            Some(current) if same_file(&current, &locked) => Ok(()),
            _ => Err(StoreError::DocsReplaced(self.docs.clone())),
        }
    }

    /// Writes the state file and the status report, DD-007.
    /// Both temporary files are written and synced before the first rename,
    /// so every failure before that rename leaves both old files unchanged,
    /// WFST-AR-00013.
    /// Only a workspace opened for a change may save.
    pub fn save(&self, plan: &Plan) -> Result<(), StoreError> {
        let Some(locked) = &self.lock else {
            panic!("save needs a workspace opened with for_change");
        };
        self.refuse_replaced_docs(locked)?;
        Self::refuse_unusable_files(&self.docs)?;
        let state = self.stage(STATE_FILE, &store::write(plan))?;
        // Until the state rename succeeds, nothing was replaced,
        // so a failure removes the staged files and leaves both old files as they were.
        let discard = |staged: &[&Staged]| {
            for file in staged {
                let _ = fs::remove_file(&file.temporary);
            }
        };
        let report = match self.stage(REPORT_FILE, &report::write(plan)) {
            Ok(report) => report,
            Err(error) => {
                discard(&[&state]);
                return Err(error);
            }
        };
        let renamed = self.refuse_replaced_docs(locked).and_then(|()| {
            fs::rename(&state.temporary, &state.target)
                .map_err(io_error("rename", &state.temporary))
        });
        if let Err(error) = renamed {
            discard(&[&state, &report]);
            return Err(error);
        }
        let finish = || -> Result<(), StoreError> {
            fs::rename(&report.temporary, &report.target)
                .map_err(io_error("rename", &report.temporary))?;
            File::open(&self.docs)
                .and_then(|docs| docs.sync_all())
                .map_err(io_error("sync", &self.docs))
        };
        finish().map_err(|error| StoreError::StateSavedReportFailed(Box::new(error)))
    }

    /// Writes and syncs the temporary file for one target,
    /// with the permissions of the file it will replace.
    fn stage(&self, name: &str, text: &str) -> Result<Staged, StoreError> {
        let target = self.docs.join(name);
        let existing = refuse_unless_regular(&target)?;
        let temporary = self.docs.join(format!(".{name}.tmp"));
        // Only a crashed earlier change can leave this file, and the lock is held,
        // so removing it cannot disturb another command.
        match fs::remove_file(&temporary) {
            Err(error) if error.kind() != ErrorKind::NotFound => {
                return Err(io_error("remove", &temporary)(error));
            }
            _ => {}
        }
        // `create_new` never follows a link: it fails when anything exists at the path.
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)
            .map_err(io_error("create", &temporary))?;
        if let Some(existing) = existing {
            file.set_permissions(existing.permissions())
                .map_err(io_error("set permissions of", &temporary))?;
        }
        file.write_all(text.as_bytes())
            .map_err(io_error("write", &temporary))?;
        file.sync_all().map_err(io_error("sync", &temporary))?;
        Ok(Staged { temporary, target })
    }
}

/// Reads a migration input file, WFST-FR-00180.
/// The file may lie outside the application, because the caller names it;
/// the tool only reads it, with the same link and regular-file checks as the state file.
pub fn read_import(path: &Path) -> Result<Plan, StoreError> {
    let Some(inspected) = refuse_unless_regular(path)? else {
        return Err(StoreError::MissingFile(path.to_path_buf()));
    };
    let file = open_checked(path, &inspected)?;
    let bytes = read_limited(file, path, &inspected)?;
    let text = state_text(bytes).map_err(StoreError::ImportFormat)?;
    store::read_import(&text).map_err(StoreError::ImportFormat)
}
