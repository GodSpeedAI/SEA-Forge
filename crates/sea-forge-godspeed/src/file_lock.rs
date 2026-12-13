//! Per-file lock shared by the godspeed file writers
//! (`pair --bootstrap`, `safe-mode`).
//!
//! The lock is an OS advisory lock on the `<target>.lock` FILE via std
//! `File::try_lock` (the `sea-forge-ledger` `with_exclusive_lock`
//! precedent; no new dependency). The kernel owns contention: a crashed
//! holder's lock is released by the kernel when its handle closes at
//! process death, so there is no stale-lock stealing and no pathname
//! deletion anywhere — acquisition never removes (or can be tricked into
//! removing) another holder's lock, and `Drop` only unlocks its own
//! handle. The empty `.lock` file itself is left in place. Waiters poll
//! `try_lock` until a bounded 5s deadline, then fail with `Contended`.
//! A foreign DIRECTORY at the lock path makes the open fail, which is a
//! typed `Io` refusal with the directory's contents preserved — fail
//! closed, the same guarantee the previous directory protocol gave.

use std::fmt;
use std::fs::{self, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};

/// Why acquiring a [`FileLock`] failed. Callers map these onto their own
/// typed errors; no variant ever carries file contents.
#[derive(Debug)]
pub(crate) enum FileLockError {
    /// The lock path could not be created/opened/polled (io error).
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

/// A held per-file lock: an OS lock on the `<target>.lock` file, held via
/// this handle and released on drop (unlock, then close).
pub(crate) struct FileLock {
    file: fs::File,
}

impl FileLock {
    pub(crate) fn acquire(path: &Path) -> Result<FileLock, FileLockError> {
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
        let lock_path = path.with_file_name(format!("{file_name}.lock"));
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&lock_path)
            .map_err(|error| FileLockError::Io {
                path: lock_path.clone(),
                error,
            })?;
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        loop {
            match file.try_lock() {
                Ok(()) => return Ok(FileLock { file }),
                Err(fs::TryLockError::WouldBlock) => {
                    if std::time::Instant::now() >= deadline {
                        return Err(FileLockError::Contended {
                            path: path.to_path_buf(),
                        });
                    }
                    std::thread::sleep(std::time::Duration::from_millis(25));
                }
                Err(fs::TryLockError::Error(error)) => {
                    return Err(FileLockError::Io {
                        path: lock_path,
                        error,
                    });
                }
            }
        }
    }
}

impl Drop for FileLock {
    fn drop(&mut self) {
        // Unlock only this handle; never unlink the lock pathname (a
        // successor may already hold the same path via its own handle).
        let _ = self.file.unlock();
    }
}
