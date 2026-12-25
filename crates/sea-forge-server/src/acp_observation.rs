//! What the host saw during one ACP episode, next to what the agent claimed.
//!
//! ACP events are the agent's own account. SEA-Forge records the executable it
//! started and the workspace files that changed, and lists where the two
//! differ. The record informs; settlement still follows the criteria.
//!
//! File names and claims are agent-controlled, so they stay out of the ledger:
//! the details go to a file in the run directory, and the ledger record holds
//! only host-made facts and that file's digest.

use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, Instant, UNIX_EPOCH};

/// Files, directories and special files together.
const MAX_ENTRIES: usize = 100_000;
/// All names in one walk, directories included.
const MAX_NAME_BYTES: usize = 4 * 1024 * 1024;
/// Larger files are told apart by size and time instead of content.
const MAX_HASHED_FILE: u64 = 16 * 1024 * 1024;
const MAX_WALK: Duration = Duration::from_secs(20);

#[derive(Serialize)]
pub(crate) struct Executable {
    pub path: String,
    pub sha256: String,
}

/// The file the endpoint's `argv[0]` starts, with its digest: a bare name comes
/// from the endpoint's own `PATH`, a relative path from the agent's directory.
pub(crate) fn executable(argv0: &str, env: &[(String, String)], cwd: &Path) -> Option<Executable> {
    let named = Path::new(argv0);
    let path = if named.components().count() > 1 || argv0.contains('/') {
        runnable(cwd.join(named))?
    } else {
        // The launcher applies repeated keys in order, so the last one wins.
        let search = env.iter().rfind(|(key, _)| key == "PATH")?;
        std::env::split_paths(&search.1).find_map(|dir| runnable(cwd.join(dir).join(named)))?
    };
    let path = std::fs::canonicalize(path).ok()?;
    let sha256 = sea_forge_evidence::sha256_file(&path).ok()?;
    Some(Executable {
        path: path.to_string_lossy().into_owned(),
        sha256,
    })
}

#[cfg(unix)]
fn runnable(path: PathBuf) -> Option<PathBuf> {
    use std::os::unix::fs::PermissionsExt;
    let meta = std::fs::metadata(&path).ok()?;
    (meta.is_file() && meta.permissions().mode() & 0o111 != 0).then_some(path)
}

#[cfg(not(unix))]
fn runnable(path: PathBuf) -> Option<PathBuf> {
    if path.is_file() {
        return Some(path);
    }
    let mut name = path.into_os_string();
    name.push(".exe");
    let path = PathBuf::from(name);
    path.is_file().then_some(path)
}

/// Every file under a workspace by relative path and state. Symlinks are
/// recorded, never followed: the agent wrote this tree.
#[derive(Default)]
pub(crate) struct Snapshot {
    files: BTreeMap<String, String>,
    complete: bool,
}

pub(crate) fn snapshot(workspace: &Path) -> Snapshot {
    let deadline = Instant::now() + MAX_WALK;
    let mut found = Snapshot::default();
    if !std::fs::symlink_metadata(workspace).is_ok_and(|meta| meta.is_dir()) {
        return found;
    }
    let mut seen = 0usize;
    let mut name_bytes = 0usize;
    let mut pending = vec![workspace.to_path_buf()];
    while let Some(dir) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            return found;
        };
        for entry in entries {
            seen += 1;
            let Ok(entry) = entry else {
                return found;
            };
            if seen > MAX_ENTRIES || Instant::now() > deadline {
                return found;
            }
            let path = entry.path();
            let Ok(meta) = std::fs::symlink_metadata(&path) else {
                return found;
            };
            name_bytes += path.as_os_str().len() - workspace.as_os_str().len();
            if name_bytes > MAX_NAME_BYTES {
                return found;
            }
            if meta.is_dir() {
                pending.push(path);
                continue;
            }
            // A name that is not UTF-8 could collide with another once converted.
            let Some(name) = path.strip_prefix(workspace).ok().and_then(slashed) else {
                return found;
            };
            found.files.insert(name, state(&path, &meta));
        }
    }
    found.complete = true;
    found
}

/// What a file holds. An unreadable, large or special file is told apart by its
/// metadata: an isolated agent's private file still shows as changed.
fn state(path: &Path, meta: &std::fs::Metadata) -> String {
    if meta.file_type().is_symlink() {
        if let Ok(target) = std::fs::read_link(path) {
            return format!("symlink:{}", target.display());
        }
    }
    if meta.is_file() && meta.len() <= MAX_HASHED_FILE {
        if let Some(bytes) = read_plain_file(path) {
            return sea_forge_evidence::sha256_bytes(&bytes);
        }
    }
    let modified = meta
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .unwrap_or_default();
    format!("metadata:{}:{}", meta.len(), modified.as_nanos())
}

/// Read a file without following a symlink or waiting on a FIFO that replaced
/// it after it was listed.
fn read_plain_file(path: &Path) -> Option<Vec<u8>> {
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        let flags = rustix::fs::OFlags::NOFOLLOW | rustix::fs::OFlags::NONBLOCK;
        options.custom_flags(flags.bits() as i32);
    }
    let file = options.open(path).ok()?;
    if !file.metadata().ok()?.is_file() {
        return None;
    }
    let mut bytes = Vec::new();
    file.take(MAX_HASHED_FILE + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    (bytes.len() as u64 <= MAX_HASHED_FILE).then_some(bytes)
}

#[derive(Default, Serialize)]
pub(crate) struct Comparison {
    /// False when the workspace or the claims were too large to compare in
    /// full. The lists are then empty: a partial one would name false changes.
    pub complete: bool,
    /// What the agent said it changed, kept even when nothing can be compared.
    pub claimed: BTreeSet<String>,
    pub changed_files: BTreeSet<String>,
    pub claimed_not_observed: BTreeSet<String>,
    pub observed_not_claimed: BTreeSet<String>,
}

pub(crate) fn compare(
    workspace: &Path,
    before: &Snapshot,
    after: &Snapshot,
    claimed: &BTreeSet<String>,
) -> Comparison {
    let canonical = std::fs::canonicalize(workspace).unwrap_or_else(|_| workspace.to_path_buf());
    let claimed: BTreeSet<String> = claimed
        .iter()
        .map(|path| relative(workspace, &canonical, path))
        .collect();
    if !before.complete || !after.complete {
        return Comparison {
            claimed,
            ..Comparison::default()
        };
    }
    let changed_files: BTreeSet<String> = before
        .files
        .keys()
        .chain(after.files.keys())
        .filter(|name| before.files.get(*name) != after.files.get(*name))
        .cloned()
        .collect();
    // A claim about a directory covers every change inside it.
    let observed: BTreeSet<String> = changed_files.iter().map(|name| folded(name)).collect();
    let claims: BTreeSet<String> = claimed.iter().map(|name| folded(name)).collect();
    // The workspace itself is a directory too; its relative name is empty.
    let whole_workspace = claims.contains("");
    let claimed_not_observed = claimed
        .iter()
        .filter(|claim| {
            if claim.is_empty() {
                return observed.is_empty();
            }
            // Sorted order puts the first name inside a directory right at or after `dir/`.
            let inside = format!("{}/", folded(claim));
            !observed.contains(&folded(claim))
                && !observed
                    .range(inside.clone()..)
                    .next()
                    .is_some_and(|name| name.starts_with(&inside))
        })
        .cloned()
        .collect();
    let observed_not_claimed = changed_files
        .iter()
        .filter(|name| {
            !whole_workspace
                && !Path::new(&folded(name))
                    .ancestors()
                    .filter_map(Path::to_str)
                    .any(|part| claims.contains(part))
        })
        .cloned()
        .collect();
    Comparison {
        complete: true,
        claimed,
        changed_files,
        claimed_not_observed,
        observed_not_claimed,
    }
}

impl Comparison {
    /// Pass every name through `redact`, after the comparison: redacting only
    /// one side would report an honest claim as a difference.
    pub fn redacted(self, redact: impl Fn(String) -> String) -> Self {
        let clean = |names: BTreeSet<String>| names.into_iter().map(&redact).collect();
        Self {
            complete: self.complete,
            claimed: clean(self.claimed),
            changed_files: clean(self.changed_files),
            claimed_not_observed: clean(self.claimed_not_observed),
            observed_not_claimed: clean(self.observed_not_claimed),
        }
    }
}

/// macOS and Windows file systems ignore case by default.
fn folded(name: &str) -> String {
    if cfg!(any(windows, target_os = "macos")) {
        name.to_lowercase()
    } else {
        name.to_owned()
    }
}

/// One spelling on every platform, so a claim and an observation can match.
fn slashed(path: &Path) -> Option<String> {
    let parts: Option<Vec<&str>> = path
        .components()
        .map(|part| part.as_os_str().to_str())
        .collect();
    Some(parts?.join("/"))
}

/// A claimed path as a workspace-relative name. A path outside the workspace
/// stays as claimed, so it can never match an observed change.
fn relative(workspace: &Path, canonical: &Path, claimed: &str) -> String {
    let path = Path::new(claimed);
    let inside = if path.is_absolute() {
        path.strip_prefix(workspace)
            .or_else(|_| path.strip_prefix(canonical))
            .ok()
    } else {
        Some(path)
    };
    inside
        .filter(|inside| {
            inside
                .components()
                .all(|part| matches!(part, Component::Normal(_) | Component::CurDir))
        })
        .and_then(|inside| {
            let clean: PathBuf = inside
                .components()
                .filter(|part| matches!(part, Component::Normal(_)))
                .collect();
            slashed(&clean)
        })
        .unwrap_or_else(|| claimed.to_owned())
}

/// Write the details once, never through a file or link the agent left there.
/// Returns the digest the ledger record carries, or `None` if nothing was
/// written.
pub(crate) fn write_details(path: &Path, details: &serde_json::Value) -> Option<String> {
    use std::io::Write;
    let bytes = serde_json::to_vec_pretty(details).ok()?;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .ok()?;
    file.write_all(&bytes).ok()?;
    Some(sea_forge_evidence::sha256_bytes(&bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claims_outside_the_workspace_never_match_and_deletions_are_seen() {
        let dir = tempfile::tempdir().unwrap();
        let workspace = dir.path().join("workspace");
        std::fs::create_dir_all(workspace.join("src")).unwrap();
        std::fs::write(workspace.join("gone.txt"), "x").unwrap();
        let before = snapshot(&workspace);
        std::fs::remove_file(workspace.join("gone.txt")).unwrap();
        std::fs::write(workspace.join("src/new.rs"), "x").unwrap();
        let absolute = workspace.join("src/new.rs").to_string_lossy().into_owned();
        let claimed = [absolute, "../escape".into(), "/etc/hosts".into()].into();
        let found = compare(&workspace, &before, &snapshot(&workspace), &claimed);
        assert_eq!(
            found.claimed_not_observed,
            ["../escape".to_string(), "/etc/hosts".into()].into()
        );
        assert_eq!(found.observed_not_claimed, ["gone.txt".to_string()].into());
        assert!(found.complete);
    }

    #[cfg(unix)]
    #[test]
    fn a_planted_symlink_is_recorded_and_not_followed() {
        let dir = tempfile::tempdir().unwrap();
        let workspace = dir.path().join("workspace");
        std::fs::create_dir(&workspace).unwrap();
        std::fs::create_dir(dir.path().join("outside")).unwrap();
        std::fs::write(dir.path().join("outside/secret"), "x").unwrap();
        let before = snapshot(&workspace);
        std::os::unix::fs::symlink(dir.path().join("outside"), workspace.join("link")).unwrap();
        let found = compare(&workspace, &before, &snapshot(&workspace), &BTreeSet::new());
        assert_eq!(found.changed_files, ["link".to_string()].into());
    }

    #[test]
    fn a_workspace_too_large_to_walk_names_no_changes() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("kept.txt"), "x").unwrap();
        let before = snapshot(dir.path());
        let partial = Snapshot::default();
        let claimed = ["kept.txt".to_string()].into();
        let found = compare(dir.path(), &before, &partial, &claimed);
        assert!(!found.complete);
        assert!(found.changed_files.is_empty() && found.claimed_not_observed.is_empty());
        assert_eq!(found.claimed, claimed);
    }

    #[cfg(unix)]
    #[test]
    fn fifos_and_unreadable_files_are_seen_without_blocking() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let before = snapshot(dir.path());
        let fifo = dir.path().join("pipe");
        assert!(std::process::Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .unwrap()
            .success());
        assert!(read_plain_file(&fifo).is_none());
        let private = dir.path().join("private");
        std::fs::write(&private, "x").unwrap();
        std::fs::set_permissions(&private, std::fs::Permissions::from_mode(0o000)).unwrap();
        let found = compare(dir.path(), &before, &snapshot(dir.path()), &BTreeSet::new());
        assert!(found.complete);
        assert_eq!(
            found.changed_files,
            ["pipe".to_string(), "private".into()].into()
        );
    }

    #[test]
    fn a_directory_claim_covers_the_changes_inside_it_only() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("old")).unwrap();
        std::fs::write(dir.path().join("old/a"), "x").unwrap();
        let before = snapshot(dir.path());
        std::fs::remove_dir_all(dir.path().join("old")).unwrap();
        std::fs::write(dir.path().join("older"), "x").unwrap();
        let claimed = ["old".to_string()].into();
        let found = compare(dir.path(), &before, &snapshot(dir.path()), &claimed);
        assert!(found.claimed_not_observed.is_empty());
        assert_eq!(found.observed_not_claimed, ["older".to_string()].into());
    }

    #[test]
    fn a_claim_on_the_workspace_itself_covers_every_change_in_it() {
        let dir = tempfile::tempdir().unwrap();
        let before = snapshot(dir.path());
        for claim in [".".to_string(), dir.path().display().to_string()] {
            let claimed = [claim].into();
            let unchanged = compare(dir.path(), &before, &snapshot(dir.path()), &claimed);
            assert_eq!(unchanged.claimed_not_observed.len(), 1);
            std::fs::write(dir.path().join("actual.txt"), "x").unwrap();
            let found = compare(dir.path(), &before, &snapshot(dir.path()), &claimed);
            assert!(found.claimed_not_observed.is_empty());
            assert!(found.observed_not_claimed.is_empty());
            std::fs::remove_file(dir.path().join("actual.txt")).unwrap();
        }
    }

    #[cfg(unix)]
    #[test]
    fn the_last_path_entry_names_the_executable_like_the_launcher() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let mut env = vec![];
        for name in ["a", "b"] {
            let bin = dir.path().join(name);
            std::fs::create_dir(&bin).unwrap();
            std::fs::write(bin.join("agent"), name).unwrap();
            std::fs::set_permissions(bin.join("agent"), std::fs::Permissions::from_mode(0o755))
                .unwrap();
            env.push(("PATH".to_string(), bin.display().to_string()));
        }
        let found = executable("agent", &env, dir.path()).unwrap();
        assert!(found.path.ends_with("b/agent"), "{}", found.path);
    }
}
