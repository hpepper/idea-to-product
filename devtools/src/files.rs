//! Reading and writing the state file and the status report of one application.
//!
//! Design decisions in `devtools/docs/DESIGN.md`:
//! DD-007 for the temporary file and rename, DD-008 for the lock,
//! and DD-009 for the refusal of symbolic links.
//! The tool touches only fixed file names inside `<app>/docs`, WFST-AR-00030.

use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Read, Write};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use crate::plan::Plan;
use crate::report;
use crate::store::{self, FormatError};

pub const STATE_FILE: &str = "PLAN_STATE.txt";
pub const REPORT_FILE: &str = "PLAN_STATUS.md";

#[derive(Debug)]
pub enum StoreError {
    /// `<app>/docs` is missing or is not a directory.
    NoDocsDirectory(PathBuf),
    /// A path the tool uses is a symbolic link, DD-009.
    SymbolicLink(PathBuf),
    Io {
        action: &'static str,
        path: PathBuf,
        source: io::Error,
    },
    Format(FormatError),
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoDocsDirectory(path) => {
                write!(f, "{} is not a directory", path.display())
            }
            Self::SymbolicLink(path) => write!(
                f,
                "{} is a symbolic link; the tool does not follow links",
                path.display()
            ),
            Self::Io {
                action,
                path,
                source,
            } => write!(f, "cannot {action} {}: {source}", path.display()),
            Self::Format(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for StoreError {}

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

/// Opens a path that `refuse_link` checked, and confirms that the opened file is the
/// inspected file, so a link swapped in between the check and the open is refused, DD-009.
fn open_checked(path: &Path, inspected: &fs::Metadata) -> Result<File, StoreError> {
    let file = File::open(path).map_err(io_error("open", path))?;
    let opened = file.metadata().map_err(io_error("inspect", path))?;
    if opened.dev() != inspected.dev() || opened.ino() != inspected.ino() {
        return Err(StoreError::SymbolicLink(path.to_path_buf()));
    }
    Ok(file)
}

/// The `docs` directory of one application.
/// A workspace opened for a change holds an exclusive lock until it is dropped.
pub struct Workspace {
    docs: PathBuf,
    /// Held only for its lock; the operating system releases the lock when the process
    /// ends, so a crashed command never leaves a stale lock behind, DD-008.
    _lock: Option<File>,
}

impl Workspace {
    fn docs_of(app: &Path) -> Result<(PathBuf, fs::Metadata), StoreError> {
        let docs = app.join("docs");
        let metadata = match refuse_link(&docs)? {
            Some(metadata) if metadata.is_dir() => metadata,
            _ => return Err(StoreError::NoDocsDirectory(docs)),
        };
        Self::refuse_linked_files(&docs)?;
        Ok((docs, metadata))
    }

    /// Every command refuses a linked state file or status report, WFST-AR-00039,
    /// before it reads or writes anything.
    fn refuse_linked_files(docs: &Path) -> Result<(), StoreError> {
        refuse_link(&docs.join(STATE_FILE))?;
        refuse_link(&docs.join(REPORT_FILE))?;
        Ok(())
    }

    /// Opens the workspace for reading; reads need no lock,
    /// because every write replaces the files atomically.
    pub fn for_reading(app: &Path) -> Result<Self, StoreError> {
        Ok(Self {
            docs: Self::docs_of(app)?.0,
            _lock: None,
        })
    }

    /// Opens the workspace for a change and waits for any other change to finish.
    pub fn for_change(app: &Path) -> Result<Self, StoreError> {
        let (docs, inspected) = Self::docs_of(app)?;
        let lock = open_checked(&docs, &inspected)?;
        lock.lock().map_err(io_error("lock", &docs))?;
        Ok(Self {
            docs,
            _lock: Some(lock),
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
        let Some(inspected) = refuse_link(&path)? else {
            return Ok(Plan::default());
        };
        let mut file = open_checked(&path, &inspected)?;
        let mut text = String::new();
        file.read_to_string(&mut text)
            .map_err(io_error("read", &path))?;
        store::read(&text).map_err(StoreError::Format)
    }

    /// Writes the state file, then the status report, each through a temporary file.
    /// Only a workspace opened for a change may save.
    pub fn save(&self, plan: &Plan) -> Result<(), StoreError> {
        assert!(
            self._lock.is_some(),
            "save needs a workspace opened with for_change"
        );
        // Checked again under the lock, before the first write,
        // so a refused save never leaves the state file changed, WFST-AR-00013.
        Self::refuse_linked_files(&self.docs)?;
        self.replace(STATE_FILE, &store::write(plan))?;
        self.replace(REPORT_FILE, &report::write(plan))?;
        let docs = File::open(&self.docs).map_err(io_error("open", &self.docs))?;
        docs.sync_all().map_err(io_error("sync", &self.docs))
    }

    /// Replaces one file atomically, DD-007:
    /// a reader sees the complete old file or the complete new file.
    fn replace(&self, name: &str, text: &str) -> Result<(), StoreError> {
        let path = self.docs.join(name);
        refuse_link(&path)?;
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
        file.write_all(text.as_bytes())
            .map_err(io_error("write", &temporary))?;
        file.sync_all().map_err(io_error("sync", &temporary))?;
        fs::rename(&temporary, &path).map_err(io_error("rename", &temporary))
    }
}
