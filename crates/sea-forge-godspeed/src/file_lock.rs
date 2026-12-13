//! Per-file directory lock shared by the godspeed file writers
//! (`pair --bootstrap`, `safe-mode`).
//!
//! Directory-create is the atomic primitive (no new dependency); a lock
//! dir older than 30s is stolen as crashed-holder residue. Removal is
//! always NON-recursive: lock dirs this code creates are empty, so a
//! non-empty or non-directory `.lock` entry is foreign data and the
//! acquire fails closed with its contents preserved. The guard removes
//! the directory on drop. Waiters poll until a bounded 5s deadline.

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Why acquiring a [`DirLock`] failed. Callers map these onto their own
/// typed errors; no variant ever carries file contents.
#[derive(Debug)]
pub(crate) enum FileLockError {
    /// The lock path could not be created/polled/removed (io error).
    Io { path: PathBuf, error: io::Error },
    /// The lock target path itself is unusable (e.g. no parent).
    Internal(String),
    /// Another holder kept the lock past the bounded wait deadline.
    Contended { path: PathBuf },
}

impl fmt::Display for FileLockError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, error } => write!(f, "{}: {error}", path.display()),
            Self::Internal(message) => write!(f, "{message}"),
            Self::Contended { path } => {
                write!(f, "{} is locked by another process", path.display())
            }
        }
    }
}

/// A held per-file lock: `<target>.lock` directory, removed on drop.
pub(crate) struct DirLock {
    dir: PathBuf,
}

impl DirLock {
    pub(crate) fn acquire(path: &Path) -> Result<DirLock, FileLockError> {
        let io_error = |error: io::Error| FileLockError::Io {
            path: path.to_path_buf(),
            error,
        };
        let parent = path.parent().ok_or_else(|| {
            FileLockError::Internal(format!(
                "file path {} has no parent directory",
                path.display()
            ))
        })?;
        fs::create_dir_all(parent).map_err(|error| FileLockError::Io {
            path: parent.to_path_buf(),
            error,
        })?;
        let file_name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| "file".to_owned());
        let dir = path.with_file_name(format!("{file_name}.lock"));
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        loop {
            match fs::create_dir(&dir) {
                Ok(()) => return Ok(DirLock { dir }),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                    // Steal a stale lock (holder crashed mid-write), else wait bounded.
                    // Removal is NON-recursive and errors propagate: lock dirs this code
                    // creates are empty, so a non-empty/non-directory entry is foreign
                    // data we must never delete — fail closed instead.
                    let stale = fs::metadata(&dir).ok().is_some_and(|m| {
                        m.is_dir()
                            && m.modified().ok().is_some_and(|modified| {
                                modified
                                    .elapsed()
                                    .is_ok_and(|age| age > std::time::Duration::from_secs(30))
                            })
                    });
                    if stale {
                        fs::remove_dir(&dir).map_err(|error| FileLockError::Io {
                            path: dir.clone(),
                            error,
                        })?;
                        continue;
                    }
                    if std::time::Instant::now() >= deadline {
                        return Err(FileLockError::Contended {
                            path: path.to_path_buf(),
                        });
                    }
                    std::thread::sleep(std::time::Duration::from_millis(25));
                }
                Err(error) => return Err(io_error(error)),
            }
        }
    }
}

impl Drop for DirLock {
    fn drop(&mut self) {
        // Non-recursive: our lock dirs are empty; never delete foreign contents.
        let _ = fs::remove_dir(&self.dir);
    }
}
