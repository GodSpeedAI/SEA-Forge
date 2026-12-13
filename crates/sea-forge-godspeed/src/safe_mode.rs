//! `godspeed safe-mode` (#147 slice 4, coordinator rulings R1/R5/R9):
//! record one outer safe-mode boot attempt into
//! `<root>/safe-mode-counter.json`.
//!
//! The counter is the file seam shared with the Workbench outer shell
//! (see `config::SafeModeCounter` for the verbatim contract): `godspeed`
//! writes it under the SEA Cell root (`--root`, else `SEA_FORGE_ROOT`,
//! else `./.sea-forge`), the Workbench writes its own under its home.
//! Recording is serialized by the same per-file OS file lock as
//! `pair --bootstrap` (`file_lock::FileLock`), written `0600` and
//! atomically (same-directory tmp file, then link for a fresh counter or
//! rename over the predecessor it read under the lock). A malformed
//! existing counter is refused untouched for manual inspection, never
//! clobbered blind — the same posture as the bootstrap file.
//!
//! The recorded `last_failure` text is operator-supplied free text: it is
//! stored in the counter file only and never echoed to stdout/stderr by
//! this subcommand or by doctor's `outer-safe-mode` check (both report
//! presence only). This subcommand writes no journal; the audit journal
//! (`safe-mode-audit.jsonl`, entries carry `id`/`recorded_at`/`kind`) is
//! Workbench-owned, and doctor counts its lines without reading entries.

use crate::config::{SafeModeCounter, WORKBENCH_HOME_ENV};
use crate::doctor::{absolutize, non_empty_env, resolve_root};
use crate::file_lock::{FileLock, FileLockError};
use serde::Serialize;
use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::{self, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

/// Upper bound on a safe-mode counter file, on both read and write: a
/// larger existing file is malformed, and a generated record that would
/// exceed it is rejected before writing (the `pair` 64 KiB precedent).
pub const MAX_COUNTER_BYTES: u64 = 64 * 1024;

pub struct SafeModeOptions {
    /// `None` means `SEA_FORGE_ROOT`, then `./.sea-forge` (doctor's rule).
    pub root: Option<PathBuf>,
    /// Failure reason recorded as `last_failure`. When absent, the
    /// previous counter's `last_failure` is preserved (`""` for a new
    /// counter).
    pub failure: Option<String>,
}

/// The recorded attempt, for the `--json` report and human rendering.
/// Carries no `last_failure` value — presence only.
#[derive(Debug, Clone, Serialize)]
pub struct SafeModeOutcome {
    /// Stable schema identifier for machine consumers.
    pub schema: &'static str,
    /// The counter file that was written.
    pub counter_path: String,
    /// Attempt count after this record.
    pub count: u64,
    /// RFC3339 UTC timestamp recorded in the counter.
    pub last_attempt_at: String,
    /// Whether a non-empty `last_failure` is recorded (value never shown).
    pub last_failure_present: bool,
}

/// Why `safe-mode` refused to record. No variant carries counter contents;
/// the recorded failure text is never included either.
#[derive(Debug)]
pub enum SafeModeError {
    /// `--failure` was empty/whitespace, contained control characters, or
    /// was too large to fit the counter record.
    InvalidFailure,
    /// An existing counter could not be interpreted; left untouched.
    CounterMalformed {
        path: PathBuf,
        reason: &'static str,
    },
    /// The counter lock was held past the bounded wait, or the counter
    /// appeared concurrently despite the lock.
    CounterRace {
        path: PathBuf,
    },
    Io {
        path: PathBuf,
        error: io::Error,
    },
    Internal(String),
}

impl fmt::Display for SafeModeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidFailure => write!(
                f,
                "--failure must be a non-empty single-line text no larger than the counter record"
            ),
            Self::CounterMalformed { path, reason } => write!(
                f,
                "refusing to replace {}: {reason}; inspect it and remove it manually if it is stale",
                path.display()
            ),
            Self::CounterRace { path } => write!(
                f,
                "counter file {} changed concurrently; refusing to overwrite it",
                path.display()
            ),
            Self::Io { path, error } => write!(f, "{}: {error}", path.display()),
            Self::Internal(message) => write!(f, "{message}"),
        }
    }
}

fn map_lock_error(error: FileLockError) -> SafeModeError {
    match error {
        FileLockError::Io { path, error } => SafeModeError::Io { path, error },
        FileLockError::Internal(message) => SafeModeError::Internal(message),
        FileLockError::Contended { path } => SafeModeError::CounterRace { path },
    }
}

pub fn run_safe_mode(options: SafeModeOptions) -> Result<SafeModeOutcome, SafeModeError> {
    let failure = options
        .failure
        .as_deref()
        .map(validate_failure)
        .transpose()?;
    let root = resolve_root(options.root);
    fs::create_dir_all(&root).map_err(|error| SafeModeError::Io {
        path: root.clone(),
        error,
    })?;
    let path = root.join(SafeModeCounter::FILE_NAME);

    // Serialize read-increment-write per file: a second process waits, then
    // re-reads under the lock, so no increment is lost (the pair pattern).
    let _lock = FileLock::acquire(&path).map_err(map_lock_error)?;
    let (base_count, previous_failure, existed) = match inspect_counter(&path) {
        CounterInspection::Missing => (0, String::new(), false),
        CounterInspection::Present(record) => (record.count, record.last_failure, true),
        CounterInspection::Malformed { reason } => {
            return Err(SafeModeError::CounterMalformed { path, reason });
        }
        CounterInspection::Io(error) => return Err(SafeModeError::Io { path, error }),
    };
    let count = base_count
        .checked_add(1)
        .ok_or_else(|| SafeModeError::Internal("safe-mode counter overflowed".to_owned()))?;
    let last_failure = failure.unwrap_or(previous_failure);
    let last_attempt_at = OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .map_err(|error| {
            SafeModeError::Internal(format!("cannot format last_attempt_at: {error}"))
        })?;
    let record = SafeModeCounter {
        count,
        last_attempt_at: last_attempt_at.clone(),
        last_failure: last_failure.clone(),
    };
    let json = serde_json::to_string_pretty(&record).map_err(|error| {
        SafeModeError::Internal(format!("cannot encode safe-mode counter: {error}"))
    })?;
    // Same 64 KiB ceiling on generated records (+ trailing newline) that
    // later calls and doctor apply to existing files: an oversized record
    // would be refused as malformed by every later read. Reject pre-write.
    if json.len() as u64 + 1 > MAX_COUNTER_BYTES {
        return Err(SafeModeError::Internal(format!(
            "generated safe-mode counter record exceeds {MAX_COUNTER_BYTES} bytes"
        )));
    }

    write_counter_file(&path, &json, existed)?;

    Ok(SafeModeOutcome {
        schema: "godspeed.safe-mode.v1",
        counter_path: path.display().to_string(),
        count,
        last_attempt_at,
        last_failure_present: !last_failure.is_empty(),
    })
}

fn validate_failure(text: &str) -> Result<String, SafeModeError> {
    let trimmed = text.trim();
    if trimmed.is_empty()
        || trimmed.len() as u64 > MAX_COUNTER_BYTES
        || trimmed.chars().any(char::is_control)
    {
        return Err(SafeModeError::InvalidFailure);
    }
    Ok(trimmed.to_owned())
}

/// Human-readable rendering, mirroring doctor's line style. It names the
/// counter, count and timestamp but never the `last_failure` value.
pub fn render_safe_mode_human(outcome: &SafeModeOutcome) -> String {
    use std::fmt::Write as _;

    let mut text = String::new();
    let _ = writeln!(
        text,
        "godspeed safe-mode: recorded attempt {}",
        outcome.count
    );
    let _ = writeln!(text, "counter: {}", outcome.counter_path);
    let _ = writeln!(text, "last_attempt_at: {}", outcome.last_attempt_at);
    let _ = writeln!(
        text,
        "last_failure: {}",
        if outcome.last_failure_present {
            "present"
        } else {
            "none"
        }
    );
    text
}

/// The safe-mode counter path under a root (Cell root or Workbench home).
pub(crate) fn counter_path_in(root: &Path) -> PathBuf {
    root.join(SafeModeCounter::FILE_NAME)
}

/// The safe-mode audit journal path under a root.
pub(crate) fn journal_path_in(root: &Path) -> PathBuf {
    root.join(SafeModeCounter::JOURNAL_FILE_NAME)
}

/// The Workbench home named by `COGNATE_WORKBENCH_HOME`, when set and
/// non-empty. Doctor reports that home's counter/journal metadata in
/// addition to the Cell root's (`outer-safe-mode` check).
pub(crate) fn workbench_home_dir() -> Option<PathBuf> {
    let raw = non_empty_env(WORKBENCH_HOME_ENV)?;
    Some(absolutize(PathBuf::from(raw.trim())))
}

/// What reading a counter file found. Reasons are static strings naming
/// the shape failure only — never file contents.
pub(crate) enum CounterInspection {
    Missing,
    Present(SafeModeCounter),
    Malformed { reason: &'static str },
    Io(io::Error),
}

/// Read and validate one counter file (regular file, size ceiling, JSON
/// schema, RFC3339 `last_attempt_at`). Shared by the writer (under lock)
/// and doctor's metadata-only check so both agree on "malformed".
pub(crate) fn inspect_counter(path: &Path) -> CounterInspection {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return CounterInspection::Missing;
        }
        Err(error) => return CounterInspection::Io(error),
    };
    if !metadata.is_file() {
        return CounterInspection::Malformed {
            reason: "not a regular file",
        };
    }
    if metadata.len() > MAX_COUNTER_BYTES {
        return CounterInspection::Malformed {
            reason: "exceeds 64 KiB",
        };
    }
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => return CounterInspection::Io(error),
    };
    let record: SafeModeCounter = match serde_json::from_slice(&bytes) {
        Ok(record) => record,
        Err(_) => {
            return CounterInspection::Malformed {
                reason: "not valid JSON for the safe-mode counter schema",
            };
        }
    };
    if OffsetDateTime::parse(&record.last_attempt_at, &Rfc3339).is_err() {
        return CounterInspection::Malformed {
            reason: "last_attempt_at is not an RFC3339 timestamp",
        };
    }
    CounterInspection::Present(record)
}

/// Metadata about one audit journal: presence and a streaming line count.
/// The journal is never loaded whole and its entries are never parsed —
/// doctor must not surface journal contents (which may carry secrets).
pub(crate) struct JournalInspection {
    pub present: bool,
    pub lines: Option<u64>,
    pub problem: Option<&'static str>,
}

pub(crate) fn inspect_journal(path: &Path) -> JournalInspection {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return JournalInspection {
                present: false,
                lines: None,
                problem: None,
            };
        }
        Err(_) => {
            return JournalInspection {
                present: false,
                lines: None,
                problem: Some("cannot be inspected"),
            };
        }
    };
    if !metadata.is_file() {
        return JournalInspection {
            present: true,
            lines: None,
            problem: Some("not a regular file"),
        };
    }
    let file = match fs::File::open(path) {
        Ok(file) => file,
        Err(_) => {
            return JournalInspection {
                present: true,
                lines: None,
                problem: Some("cannot be read"),
            };
        }
    };
    // Streaming count: chunked reads, newline bytes only. A final line
    // without a trailing newline still counts as a line.
    let mut reader = BufReader::with_capacity(8192, file);
    let mut buffer = [0_u8; 8192];
    let mut newlines: u64 = 0;
    let mut total: u64 = 0;
    let mut last_byte: u8 = b'\n';
    loop {
        match reader.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => {
                let chunk = &buffer[..read];
                newlines += chunk.iter().filter(|byte| **byte == b'\n').count() as u64;
                total += read as u64;
                if let Some(byte) = chunk.last() {
                    last_byte = *byte;
                }
            }
            Err(_) => {
                return JournalInspection {
                    present: true,
                    lines: None,
                    problem: Some("cannot be read"),
                };
            }
        }
    }
    let lines = newlines + u64::from(total > 0 && last_byte != b'\n');
    JournalInspection {
        present: true,
        lines: Some(lines),
        problem: None,
    }
}

/// Write `json` to a same-directory tmp file (0600 on Unix from create),
/// sync it, then commit under the caller's lock: hard-link for a fresh
/// counter (fails if a racing writer appeared), rename over the
/// predecessor this invocation read.
fn write_counter_file(path: &Path, json: &str, existed: bool) -> Result<(), SafeModeError> {
    let parent = path.parent().ok_or_else(|| {
        SafeModeError::Internal(format!(
            "safe-mode counter path {} has no parent directory",
            path.display()
        ))
    })?;
    fs::create_dir_all(parent).map_err(|error| SafeModeError::Io {
        path: parent.to_path_buf(),
        error,
    })?;

    let tmp = tmp_path(path);
    let mut file = create_tmp(&tmp)?;
    if let Err(error) = file
        .write_all(json.as_bytes())
        .and_then(|()| file.write_all(b"\n"))
        .and_then(|()| file.sync_all())
    {
        drop(file);
        let _ = fs::remove_file(&tmp);
        return Err(SafeModeError::Io {
            path: tmp.clone(),
            error,
        });
    }
    drop(file);
    set_owner_only(&tmp)?;

    commit_tmp(&tmp, path, existed)
}

fn tmp_path(path: &Path) -> PathBuf {
    let file_name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| SafeModeCounter::FILE_NAME.to_owned());
    path.with_file_name(format!("{file_name}.tmp-{}", std::process::id()))
}

fn open_create_new(tmp: &Path) -> io::Result<fs::File> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    // Create owner-only from the first byte (default mode is 0666 & ~umask).
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(tmp)
}

fn create_tmp(tmp: &Path) -> Result<fs::File, SafeModeError> {
    let io_error = |error: io::Error| SafeModeError::Io {
        path: tmp.to_path_buf(),
        error,
    };
    match open_create_new(tmp) {
        Ok(file) => Ok(file),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            // A same-pid tmp can only be stale (crashed prior run); the
            // lock is held, so no live writer owns it. Retry exactly once.
            fs::remove_file(tmp).map_err(io_error)?;
            open_create_new(tmp).map_err(io_error)
        }
        Err(error) => Err(io_error(error)),
    }
}

#[cfg(unix)]
fn set_owner_only(path: &Path) -> Result<(), SafeModeError> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o600)).map_err(|error| {
        SafeModeError::Io {
            path: path.to_path_buf(),
            error,
        }
    })
}

#[cfg(not(unix))]
fn set_owner_only(_path: &Path) -> Result<(), SafeModeError> {
    Ok(())
}

fn commit_tmp(tmp: &Path, path: &Path, existed: bool) -> Result<(), SafeModeError> {
    let io_error = |error: io::Error| SafeModeError::Io {
        path: path.to_path_buf(),
        error,
    };
    let remove_tmp = |result: Result<(), SafeModeError>| {
        let _ = fs::remove_file(tmp);
        result
    };

    if existed {
        // Atomic replace by rename over the predecessor read and
        // validated under the lock this invocation holds. On ANY rename
        // error, return that error and keep the predecessor intact —
        // never a remove-then-rename fallback, which would delete the
        // existing counter and restart the count at 1 if the second
        // rename then failed (#147 PR #245 review).
        return remove_tmp(match fs::rename(tmp, path) {
            Ok(()) => Ok(()),
            Err(error) => Err(io_error(error)),
        });
    }

    match fs::hard_link(tmp, path) {
        Ok(()) => remove_tmp(Ok(())),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            remove_tmp(Err(SafeModeError::CounterRace {
                path: path.to_path_buf(),
            }))
        }
        Err(error) => remove_tmp(Err(io_error(error))),
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::MetadataExt;

    /// A failed rename must preserve the predecessor byte-for-byte, never
    /// delete-then-retry: a cross-device rename fails deterministically
    /// while unlinking the predecessor would succeed (the loss the old
    /// fallback caused). Skipped where the probe dir shares a filesystem
    /// with the tempdir.
    #[test]
    fn failed_rename_preserves_existing_counter() {
        let dir = tempfile::tempdir().expect("temp dir");
        let target = dir.path().join(SafeModeCounter::FILE_NAME);
        fs::write(&target, "predecessor\n").expect("write predecessor");
        let shm = Path::new("/dev/shm");
        if !shm.is_dir()
            || fs::metadata(shm).expect("stat /dev/shm").dev()
                == fs::metadata(dir.path()).expect("stat tempdir").dev()
        {
            return;
        }
        let tmp = shm.join(format!("safe-mode-counter-test-{}.tmp", std::process::id()));
        fs::write(&tmp, "candidate\n").expect("write cross-device candidate");

        let result = commit_tmp(&tmp, &target, true);

        assert!(result.is_err(), "cross-device rename fails");
        assert_eq!(
            fs::read_to_string(&target).expect("read predecessor"),
            "predecessor\n",
            "predecessor preserved on rename failure"
        );
        assert!(!tmp.exists(), "candidate tmp cleaned up");

        // Control: a same-directory commit still replaces atomically.
        let tmp = dir.path().join("safe-mode-counter.json.tmp-control");
        fs::write(&tmp, "candidate\n").expect("write candidate");
        commit_tmp(&tmp, &target, true).expect("same-dir commit succeeds");
        assert_eq!(
            fs::read_to_string(&target).expect("read replaced"),
            "candidate\n"
        );
    }
}
