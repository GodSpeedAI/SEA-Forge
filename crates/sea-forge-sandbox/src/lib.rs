use sea_forge_core::{errors::ForgeError, types::*};
use std::{
    fmt, fs,
    path::{Component, Path, PathBuf},
};

mod artifact_output;
#[cfg(target_os = "linux")]
pub mod cgroup;
pub mod environment;
#[cfg(target_os = "linux")]
pub mod isolated;
pub mod jail;
pub mod local;
mod observation;
pub mod openshell;
#[cfg(target_os = "linux")]
pub mod socket_policy;
#[cfg(target_os = "linux")]
pub mod syscall_filter;
#[cfg(target_os = "linux")]
pub mod workload;
#[cfg(unix)]
mod write_staging;

pub use observation::{open_observation_file, open_observation_root};

pub use environment::{
    demo_environment, load_pinned_environment, materialize_base, parse_env_ref,
    parse_evaluator_score, store_builtin_environment, BaseFile, EnvironmentSpec, Evaluator,
    Provides, ScoreFrom,
};
#[cfg(target_os = "linux")]
pub use isolated::IsolatedSandbox;
pub use jail::JailSandbox;
pub use local::LocalSandbox;
pub use openshell::{
    projection_identity, ApprovedProjection, OpenShellBinding, OpenShellSandbox, ProjectionIdentity,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SandboxClass {
    Local,
    Jail,
    /// One exclusive subordinate host identity per execution (SEC-01).
    Isolated,
    Microvm,
    OpenShell,
}

impl fmt::Display for SandboxClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SandboxClass::Local => write!(f, "local"),
            SandboxClass::Jail => write!(f, "jail"),
            SandboxClass::Isolated => write!(f, "isolated"),
            SandboxClass::Microvm => write!(f, "microvm"),
            SandboxClass::OpenShell => write!(f, "openshell"),
        }
    }
}

impl std::str::FromStr for SandboxClass {
    type Err = ForgeError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "local" => Ok(SandboxClass::Local),
            "jail" => Ok(SandboxClass::Jail),
            "isolated" => Ok(SandboxClass::Isolated),
            "microvm" => Ok(SandboxClass::Microvm),
            "openshell" => Ok(SandboxClass::OpenShell),
            other => Err(ForgeError::Input(format!("unknown sandbox class: {other}"))),
        }
    }
}

/// Outbound/listening network posture a jail-class run is permitted.
///
/// Derived from authority/policy (the grant's `network` boundary), never from
/// child-controlled input. The default is [`NetworkPosture::Denied`]: a jail
/// run may not open outbound TCP connections or bind/listen on TCP sockets.
///
/// Scope note: enforcement is TCP-only (Landlock v4+ `AccessNet::{BindTcp,
/// ConnectTcp}`). UDP and raw sockets are an explicitly documented, out-of-scope
/// gap — Landlock has no coverage for them through ABI v6 (see
/// `docs/decisions/ADR-002-audit-remediation-dependencies.md` §2).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum NetworkPosture {
    /// No outbound TCP connect and no TCP bind/listen (default, fail-closed).
    #[default]
    Denied,
    /// Explicit grant: only the listed TCP ports may be bound and connected to.
    /// An empty port list is equivalent to [`NetworkPosture::Denied`] and is
    /// normalized to it at construction time.
    AllowTcpPorts(Vec<u16>),
}

impl NetworkPosture {
    /// Build a posture from an authority-derived set of granted TCP ports.
    /// An empty grant collapses to [`NetworkPosture::Denied`] so that "no ports
    /// granted" and "network denied" are the same fail-closed state.
    pub fn from_granted_ports(ports: impl IntoIterator<Item = u16>) -> Self {
        let mut ports: Vec<u16> = ports.into_iter().collect();
        ports.sort_unstable();
        ports.dedup();
        if ports.is_empty() {
            NetworkPosture::Denied
        } else {
            NetworkPosture::AllowTcpPorts(ports)
        }
    }

    /// TCP ports this posture explicitly grants (empty when denied).
    pub fn granted_ports(&self) -> &[u16] {
        match self {
            NetworkPosture::Denied => &[],
            NetworkPosture::AllowTcpPorts(ports) => ports,
        }
    }
}

#[derive(Clone, Debug)]
pub struct SandboxSpec {
    pub workspace_root: PathBuf,
    pub artifacts_root: PathBuf,
    /// Authority-derived network posture. Defaults to [`NetworkPosture::Denied`].
    pub network: NetworkPosture,
    /// Asked while a job runs. When it no longer holds, the job is ended as at its time limit.
    pub standing: sea_forge_core::standing::Standing,
}

#[derive(Clone, Debug)]
pub struct SandboxHandle {
    pub class: SandboxClass,
    pub spec: SandboxSpec,
}

#[derive(Clone, Debug)]
pub struct RelPath(pub String);

#[derive(Debug)]
pub struct SandboxError {
    pub class: &'static str,
    pub message: String,
}

impl SandboxError {
    pub fn new(class: &'static str, message: impl Into<String>) -> Self {
        Self {
            class,
            message: message.into(),
        }
    }
}

impl fmt::Display for SandboxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.class, self.message)
    }
}

impl std::error::Error for SandboxError {}

impl From<SandboxError> for ForgeError {
    fn from(e: SandboxError) -> Self {
        ForgeError::Config {
            class: e.class,
            path: PathBuf::new(),
            message: e.message,
        }
    }
}

pub trait ExecutionSandbox {
    fn class(&self) -> SandboxClass;
    fn prepare(&self, spec: &SandboxSpec) -> Result<SandboxHandle, SandboxError>;
    fn execute(
        &self,
        h: &SandboxHandle,
        req: &ExecutionRequest,
    ) -> Result<ExecutionResult, SandboxError>;
    fn collect_artifacts(
        &self,
        h: &SandboxHandle,
        paths: &[RelPath],
    ) -> Result<Vec<ArtifactRef>, SandboxError>;
    fn destroy(&self, h: SandboxHandle) -> Result<(), SandboxError>;
}

/// How the wait for a job ended.
#[derive(Debug)]
pub(crate) enum Waited {
    Exited(std::process::ExitStatus),
    /// It still runs and has to be ended. The status says why.
    Ended(ExecutionStatus),
}

impl Waited {
    /// The exit status when there is one, and what the wait makes of the job.
    pub(crate) fn split(self) -> (Option<std::process::ExitStatus>, ExecutionStatus) {
        match self {
            Self::Exited(status) => (Some(status), ExecutionStatus::Completed),
            Self::Ended(why) => (None, why),
        }
    }
}

/// How often a wait asks whether the job may go on.
pub(crate) const STANDING_INTERVAL: std::time::Duration = std::time::Duration::from_millis(250);

/// Waits for a job for as long as it may run: up to `limit`, and only while the
/// authority it was started under stands.
pub(crate) fn wait_while_standing(
    child: &mut std::process::Child,
    limit: std::time::Duration,
    standing: &sea_forge_core::standing::Standing,
) -> std::io::Result<Waited> {
    use wait_timeout::ChildExt;
    let started = std::time::Instant::now();
    let watch = standing.watch();
    loop {
        let left = limit.saturating_sub(started.elapsed());
        if let Some(status) = child.wait_timeout(left.min(STANDING_INTERVAL))? {
            return Ok(Waited::Exited(status));
        }
        if started.elapsed() >= limit {
            return Ok(Waited::Ended(ExecutionStatus::TimedOut));
        }
        if !watch.holds() {
            return Ok(Waited::Ended(ExecutionStatus::Withdrawn));
        }
    }
}

/// Select a sandbox backend for the given class.
/// Returns an error if the class is unavailable on this host.
pub fn select_sandbox(class: SandboxClass) -> Result<Box<dyn ExecutionSandbox>, SandboxError> {
    match class {
        SandboxClass::Local => Ok(Box::new(LocalSandbox)),
        SandboxClass::Jail => Ok(Box::new(JailSandbox::new()?)),
        #[cfg(target_os = "linux")]
        SandboxClass::Isolated => Ok(Box::new(IsolatedSandbox::new(Vec::new())?)),
        #[cfg(not(target_os = "linux"))]
        SandboxClass::Isolated => Err(SandboxError::new(
            "workload_isolation_unavailable",
            "isolated workloads require Linux",
        )),
        SandboxClass::Microvm => Err(SandboxError::new(
            "unsupported_sandbox_class_error",
            "microvm backend is not available",
        )),
        SandboxClass::OpenShell => Err(SandboxError::new(
            "openshell_binding_missing",
            "the openshell backend needs a projection binding; use select_openshell",
        )),
    }
}

/// The OpenShell backend cannot be selected by class alone: it must be bound
/// to the DomainForge projection that defines the sandbox.
pub fn select_openshell(binding: OpenShellBinding) -> Box<dyn ExecutionSandbox> {
    Box::new(OpenShellSandbox::new(binding))
}

pub fn validate_relative_path(path: &str) -> Result<(), ForgeError> {
    // Delegates to the shared canonical-path primitive (sea_forge_core::path).
    // In addition to the permissive charset/component checks, it rejects the
    // ambiguous spellings `a//b`, `a/./b`, and `a/` so a non-canonical path
    // can never alias a canonical one through materialization.
    sea_forge_core::path::validate_relative_path(path)
}

/// Purely lexical safe join for paths that may not exist yet.
///
/// Unlike [`safe_join`], this performs no filesystem access: it does not
/// canonicalize `root`, create parents, or inspect symlinks. It is the correct
/// primitive for validating an untrusted, manifest-controlled path *before* the
/// first filesystem mutation (e.g. before a staging subtree is created).
///
/// It rejects any path that [`validate_relative_path`] rejects (absolute paths,
/// `..`, root/prefix components, non `[A-Za-z0-9._/-]` characters). In addition
/// it rejects ambiguous spellings — empty segments (from `a//b` or a trailing
/// `/`) and `.` segments (from `a/./b`) — so every accepted input has exactly
/// one canonical, unambiguous rendering. Callers relying on this for
/// duplicate-detection get a single normalized form per logical destination.
///
/// The returned path is `root` joined with the validated, normalized relative
/// path. Symlink-parent escapes are NOT covered here (they require filesystem
/// inspection); use [`safe_join`] for the final write once parents exist.
pub fn safe_lexical_join(root: &Path, rel: &str) -> Result<PathBuf, ForgeError> {
    validate_relative_path(rel)?;
    let relative = Path::new(rel);
    let mut normalized = PathBuf::new();
    for component in relative.components() {
        match component {
            Component::Normal(name) => normalized.push(name),
            Component::CurDir => {
                return Err(ForgeError::UnsafePath(format!(
                    "ambiguous relative path (`.` segment): {rel}"
                )))
            }
            // `validate_relative_path` already rejects these, but stay total.
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(ForgeError::UnsafePath(format!(
                    "unsafe relative path: {rel}"
                )))
            }
        }
    }
    // An empty segment (e.g. `a//b`, `a/`, or `/`) collapses under `components()`
    // above; detect it via the raw spelling so `a//b` and `a/b` cannot alias.
    if rel != "." && (rel.contains("//") || rel.ends_with('/') || rel.starts_with('/')) {
        return Err(ForgeError::UnsafePath(format!(
            "ambiguous relative path (empty segment): {rel}"
        )));
    }
    if normalized.as_os_str().is_empty() {
        return Err(ForgeError::UnsafePath(format!(
            "empty relative path: {rel}"
        )));
    }
    Ok(root.join(normalized))
}

pub fn safe_join(root: &Path, rel: &str) -> Result<PathBuf, ForgeError> {
    validate_relative_path(rel)?;
    fs::create_dir_all(root).map_err(|e| ForgeError::io("create workspace", e))?;
    let canonical_root = root
        .canonicalize()
        .map_err(|e| ForgeError::io("canonicalize workspace", e))?;
    if rel == "." {
        return Ok(canonical_root);
    }
    let relative = Path::new(rel);
    checked_parent(&canonical_root, relative, rel, true)?;
    let candidate = canonical_root.join(relative);
    if fs::symlink_metadata(&candidate).is_ok_and(|metadata| metadata.file_type().is_symlink()) {
        return Err(ForgeError::UnsafePath(format!(
            "target is a symlink: {rel}"
        )));
    }
    Ok(candidate)
}
pub fn safe_existing(root: &Path, rel: &str) -> Result<PathBuf, ForgeError> {
    validate_relative_path(rel)?;
    let canonical_root = root
        .canonicalize()
        .map_err(|e| ForgeError::io("canonicalize workspace", e))?;
    let relative = Path::new(rel);
    checked_parent(&canonical_root, relative, rel, false)?;
    let candidate = canonical_root.join(relative);
    if fs::symlink_metadata(&candidate)
        .map_err(|e| ForgeError::io("inspect existing workspace path", e))?
        .file_type()
        .is_symlink()
    {
        return Err(ForgeError::UnsafePath(format!(
            "existing path is a symlink: {rel}"
        )));
    }
    let canonical = candidate
        .canonicalize()
        .map_err(|e| ForgeError::io("canonicalize existing workspace path", e))?;
    if !canonical.starts_with(&canonical_root) {
        return Err(ForgeError::UnsafePath(format!(
            "existing path escapes workspace: {rel}"
        )));
    }
    Ok(canonical)
}
/// Windows: every parent component is walked through pinned directory
/// handles (`sea_forge_os::PinnedDir`). Reparse points are refused, and each
/// step is checked to stay inside `canonical_root`. With `create_missing`, a
/// missing component is created under its pinned parent, one at a time. The
/// previous pathname-based `create_dir` could follow a junction swapped in
/// after validation, so it is not used on Windows.
#[cfg(windows)]
fn checked_parent(
    canonical_root: &Path,
    relative: &Path,
    original: &str,
    create_missing: bool,
) -> Result<PathBuf, ForgeError> {
    let parent = relative
        .parent()
        .ok_or_else(|| ForgeError::UnsafePath(original.into()))?;
    let names: Vec<&std::ffi::OsStr> = parent
        .components()
        .filter_map(|component| match component {
            Component::Normal(name) => Some(name),
            _ => None,
        })
        .collect();
    pinned_walk(canonical_root, &names, create_missing)?;
    Ok(canonical_root.join(parent))
}

#[cfg(not(windows))]
fn checked_parent(
    canonical_root: &Path,
    relative: &Path,
    original: &str,
    create_missing: bool,
) -> Result<PathBuf, ForgeError> {
    let parent = relative
        .parent()
        .ok_or_else(|| ForgeError::UnsafePath(original.into()))?;
    let mut safe_parent = canonical_root.to_path_buf();
    for component in parent.components() {
        let Component::Normal(name) = component else {
            continue;
        };
        let next = safe_parent.join(name);
        match fs::symlink_metadata(&next) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                return Err(ForgeError::UnsafePath(format!(
                    "parent is a symlink: {original}"
                )))
            }
            Ok(metadata) if !metadata.is_dir() => {
                return Err(ForgeError::UnsafePath(format!(
                    "parent is not a directory: {original}"
                )))
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound && create_missing => {
                fs::create_dir(&next)
                    .map_err(|error| ForgeError::io("create workspace parent", error))?
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Err(ForgeError::UnsafePath(format!(
                    "parent does not exist: {original}"
                )))
            }
            Err(error) => return Err(ForgeError::io("inspect workspace parent", error)),
        }
        safe_parent = next;
    }
    Ok(safe_parent)
}
/// F-25.i / F04 / F32: replaces the destination entry, never writing an
/// existing inode. The bytes go to a fresh temp file created with
/// `O_CREAT|O_EXCL|O_NOFOLLOW` inside a protected 0700 staging directory
/// (a child of the destination's parent, which is opened with
/// `O_DIRECTORY|O_NOFOLLOW`). The temp file is fsynced and then renamed over
/// the destination with `renameat`, with the staging descriptor as the
/// rename source — a writer of the destination directory cannot substitute
/// it. An existing hard link to the old entry therefore keeps its bytes,
/// because only the directory entry changes. A symlink at the destination is
/// refused before anything is written, and a directory fails with `EISDIR`.
///
/// The parent is opened by path, and its containment is not checked here.
/// Callers that need containment use `safe_write_within`. A concurrent hard
/// link created after the check is harmless: the rename replaces the entry,
/// and the link keeps the old inode, so no race can make this write reach a
/// shared inode.
#[cfg(unix)]
pub fn safe_write(destination: &Path, bytes: &[u8]) -> Result<(), ForgeError> {
    use rustix::fs::{Mode, OFlags};

    let parent = destination.parent().ok_or_else(|| {
        ForgeError::UnsafePath(format!(
            "destination has no parent: {}",
            destination.display()
        ))
    })?;
    let name = destination.file_name().ok_or_else(|| {
        ForgeError::UnsafePath(format!(
            "destination has no file name: {}",
            destination.display()
        ))
    })?;
    let dir = rustix::fs::open(
        parent,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .map_err(|error| {
        ForgeError::io(
            format!("open planned file {}", destination.display()),
            std::io::Error::from(error),
        )
    })?;
    write_entry_unix(&dir, destination, name, bytes)
}

/// Unix: replaces the entry `name` inside the already-open directory `dir`.
/// Shared by `safe_write` and `safe_write_within`. The bytes go to a fresh
/// `O_CREAT|O_EXCL` temp file inside a protected staging directory (see
/// `write_staging`), which is fsynced and then renamed over `name` with the
/// staging descriptor as the rename source — a writer of the destination
/// directory therefore has no temp name it could substitute. Afterwards the
/// entry is checked against the written file (see below).
#[cfg(unix)]
fn write_entry_unix(
    dir: &std::os::fd::OwnedFd,
    destination: &Path,
    name: &std::ffi::OsStr,
    bytes: &[u8],
) -> Result<(), ForgeError> {
    write_entry_unix_inner(dir, destination, name, bytes, None)
}

/// `pause` runs after the temp file is created and synced but before it is
/// published — exactly the window a concurrent writer of the destination
/// directory would race. Tests drive it to replay the substitution attack
/// deterministically instead of racing a one-call API.
#[cfg(unix)]
fn write_entry_unix_inner(
    dir: &std::os::fd::OwnedFd,
    destination: &Path,
    name: &std::ffi::OsStr,
    bytes: &[u8],
    pause: Option<&dyn Fn()>,
) -> Result<(), ForgeError> {
    use rustix::fs::AtFlags;
    use rustix::io::Errno;
    use std::io::Write;

    let open_error = |error: Errno| {
        ForgeError::io(
            format!("open planned file {}", destination.display()),
            std::io::Error::from(error),
        )
    };
    // The mode of an existing entry is kept; a new file gets 0666 minus the umask.
    let mode = match rustix::fs::statat(dir, name, AtFlags::SYMLINK_NOFOLLOW) {
        Ok(stat) => match stat.st_mode & libc::S_IFMT {
            libc::S_IFLNK => {
                return Err(ForgeError::UnsafePath(format!(
                    "destination {} was swapped to a symlink during materialization",
                    destination.display()
                )))
            }
            libc::S_IFDIR => {
                return Err(open_error(Errno::ISDIR));
            }
            _ => stat.st_mode & 0o7777,
        },
        Err(Errno::NOENT) => 0o666,
        Err(error) => return Err(open_error(error)),
    };
    let staging = match write_staging::StagingDir::create(dir) {
        Ok(staging) => staging,
        Err(write_staging::StagingCreateError::Rebind) => {
            return Err(ForgeError::UnsafePath(format!(
                "write staging directory for {} was substituted during materialization",
                destination.display()
            )))
        }
        Err(write_staging::StagingCreateError::Io(error)) => {
            return Err(ForgeError::io(
                format!(
                    "create write staging directory for {}",
                    destination.display()
                ),
                error,
            ))
        }
    };
    let (mut file, temp_name) = match staging.new_temp(name, mode) {
        Ok(pair) => pair,
        Err(error) => {
            // Do not leave an empty staging directory behind in the destination.
            staging.remove(dir);
            return Err(ForgeError::io(
                format!("open staged temp for {}", destination.display()),
                error,
            ));
        }
    };
    let outcome = file
        .write_all(bytes)
        .and_then(|()| file.sync_all())
        .and_then(|()| {
            if let Some(pause) = pause {
                pause();
            }
            staging.publish(temp_name.as_os_str(), dir, name)
        });
    if outcome.is_err() {
        staging.discard_temp(temp_name.as_os_str());
    }
    staging.remove(dir);
    // No fallback to a destination-directory temp: a staging or write
    // failure is a failed write.
    outcome.map_err(|error| ForgeError::io("write planned file", error))?;
    // F32: after the rename, the entry must be the regular file just written.
    // The staged rename source is unreachable from the destination directory,
    // so a destination-side writer cannot substitute it; the check is kept as
    // belt-and-suspenders for the destination entry itself. A mismatch is
    // reported as an error, never as success.
    let substituted = || {
        ForgeError::UnsafePath(format!(
            "destination {} was substituted during materialization",
            destination.display()
        ))
    };
    let written = rustix::fs::fstat(&file).map_err(|error| {
        ForgeError::io(
            format!("stat planned file {}", destination.display()),
            std::io::Error::from(error),
        )
    })?;
    let entry =
        rustix::fs::statat(dir, name, AtFlags::SYMLINK_NOFOLLOW).map_err(|_| substituted())?;
    if entry.st_dev != written.st_dev
        || entry.st_ino != written.st_ino
        || (entry.st_mode & libc::S_IFMT) != libc::S_IFREG
    {
        return Err(substituted());
    }
    // Review pass 1 (Medium-6): a same-uid attacker that can traverse the
    // staging dir can overwrite the temp IN PLACE (keeping dev/ino/type), so
    // the identity check alone cannot prove the published bytes. Review pass
    // 2 (R1/R9): the content comparison reads through the RETAINED staging
    // descriptor — the read-write handle that wrote the bytes, still open on
    // the published inode after the rename — and never through a fresh
    // pathname open of `name`. A pathname reopen would resolve the name anew
    // inside this verifier, where a same-uid swap to a symlink (following it
    // after the no-follow stat), a blocking FIFO, or an unbounded device
    // would redirect or exhaust the read, and a mode-0200 destination would
    // refuse a RDONLY reopen outright (R9). The dev/ino + regular-file match
    // above pins the published entry to this descriptor's inode, so the read
    // below IS the published content; it is bounded at exactly one byte
    // beyond the expected length, so even the retained inode cannot grow the
    // read or block it (regular-file pread, no unbounded buffering). The
    // same-uid residual stays explicit: these checks cannot make a mutable
    // same-uid destination permanently immutable once this call returns.
    let limit = bytes.len() + 1;
    let mut published_bytes = Vec::with_capacity(limit);
    {
        use std::io::ErrorKind;
        use std::os::unix::fs::FileExt;
        let mut buffer = [0u8; 4096];
        let mut offset = 0u64;
        while published_bytes.len() < limit {
            let want = (limit - published_bytes.len()).min(buffer.len());
            match file.read_at(&mut buffer[..want], offset) {
                // EOF: the inode is shorter than the write's bytes.
                Ok(0) => break,
                Ok(n) => {
                    published_bytes.extend_from_slice(&buffer[..n]);
                    offset += n as u64;
                }
                Err(error) if error.kind() == ErrorKind::Interrupted => {}
                Err(error) => {
                    return Err(ForgeError::io("read published file", error));
                }
            }
        }
    }
    if published_bytes.len() != bytes.len() || {
        use sha2::{Digest, Sha256};
        Sha256::digest(&published_bytes)[..] != Sha256::digest(bytes)[..]
    } {
        // The published entry does not carry this write's bytes: it was
        // replaced in place after staging (same-uid tamper) and then
        // published by the rename before this check. Unlink it — this write
        // has proven the entry is not its output, and leaving attacker
        // bytes at the destination name would extend the tamper past this
        // call. Removal failure is appended context, never a silent pass.
        let removed = rustix::fs::unlinkat(dir, name, AtFlags::empty());
        return Err(ForgeError::UnsafePath(format!(
            "published bytes of {} differ from the bytes this write staged; the file was \
             modified in place between staging and publication and has been removed \
             (unlink: {:?})",
            destination.display(),
            removed.map(|_| "removed").map_err(|e| e.to_string()),
        )));
    }
    let _ = rustix::fs::fsync(dir);
    Ok(())
}

/// Windows: `safe_write` without an authorized root. The destination's parent
/// is pinned (see `sea_forge_os::PinnedDir`), and the entry is replaced
/// atomically through that pinned directory. No containment check runs,
/// because no root is given.
#[cfg(windows)]
pub fn safe_write(destination: &Path, bytes: &[u8]) -> Result<(), ForgeError> {
    let parent = destination.parent().ok_or_else(|| {
        ForgeError::UnsafePath(format!(
            "destination has no parent: {}",
            destination.display()
        ))
    })?;
    let name = destination.file_name().ok_or_else(|| {
        ForgeError::UnsafePath(format!(
            "destination has no file name: {}",
            destination.display()
        ))
    })?;
    let dir = pin_path(parent)?;
    write_entry_windows(dir, destination, name, bytes)
}

/// Writes `bytes` to `destination`, which must resolve inside `root`.
///
/// Windows: the destination's parent chain is walked from the canonical root
/// with every directory pinned (no `FILE_SHARE_DELETE`), reparse points
/// refused, and each resolved path checked to stay inside `root`. The entry
/// is then replaced atomically inside the pinned parent. A hard link to the
/// old entry is never written. A destination that is a symlink or junction,
/// or a directory, is refused before anything is written.
#[cfg(windows)]
pub fn safe_write_within(root: &Path, destination: &Path, bytes: &[u8]) -> Result<(), ForgeError> {
    let canonical_root = root
        .canonicalize()
        .map_err(|e| ForgeError::io("canonicalize workspace", e))?;
    let relative = destination
        .strip_prefix(&canonical_root)
        .or_else(|_| destination.strip_prefix(root))
        .map_err(|_| {
            ForgeError::UnsafePath(format!(
                "destination {} resolves outside the workspace",
                destination.display()
            ))
        })?;
    let names = normal_components(relative, destination)?;
    let (file_name, parents) = names.split_last().ok_or_else(|| {
        ForgeError::UnsafePath(format!(
            "destination is not a file: {}",
            destination.display()
        ))
    })?;
    let dir = pinned_walk(&canonical_root, parents, false)?;
    write_entry_windows(dir, destination, file_name, bytes)
}

/// Unix: writes `bytes` to `destination`, which must resolve inside `root`.
///
/// `root` is canonicalized, and the destination must sit under it (the raw
/// `root` prefix is also accepted). Only plain path components are allowed.
/// The root is opened with `O_DIRECTORY`, and each parent component is opened
/// relative to the previous directory with `O_DIRECTORY|O_NOFOLLOW`, so a
/// symlink ancestor fails as `UnsafePath`. The entry is then replaced through
/// the final directory descriptor (`write_entry_unix`).
///
/// Residual: a directory that is already open can still be renamed elsewhere
/// by a concurrent writer. The descriptor stays bound to the inode, so the
/// write lands in the moved directory. That relocation is not excluded here.
#[cfg(unix)]
pub fn safe_write_within(root: &Path, destination: &Path, bytes: &[u8]) -> Result<(), ForgeError> {
    let canonical_root = root
        .canonicalize()
        .map_err(|e| ForgeError::io("canonicalize workspace", e))?;
    let relative = destination
        .strip_prefix(&canonical_root)
        .or_else(|_| destination.strip_prefix(root))
        .map_err(|_| {
            ForgeError::UnsafePath(format!(
                "destination {} resolves outside the workspace",
                destination.display()
            ))
        })?;
    let names = normal_components(relative, destination)?;
    let (file_name, parents) = names.split_last().ok_or_else(|| {
        ForgeError::UnsafePath(format!(
            "destination is not a file: {}",
            destination.display()
        ))
    })?;
    let dir = pinned_walk_unix(&canonical_root, parents, destination)?;
    write_entry_unix(&dir, destination, file_name, bytes)
}

#[cfg(unix)]
fn pinned_walk_unix(
    canonical_root: &Path,
    parents: &[&std::ffi::OsStr],
    destination: &Path,
) -> Result<std::os::fd::OwnedFd, ForgeError> {
    use rustix::fs::{Mode, OFlags};
    use rustix::io::Errno;

    let mut dir = rustix::fs::open(
        canonical_root,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .map_err(|error| ForgeError::io("open workspace root", std::io::Error::from(error)))?;
    for parent in parents {
        dir = rustix::fs::openat(
            &dir,
            *parent,
            OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            Mode::empty(),
        )
        .map_err(|error| match error {
            Errno::LOOP | Errno::NOTDIR => ForgeError::UnsafePath(format!(
                "parent is a symlink or not a directory: {}",
                destination.display()
            )),
            other => ForgeError::io(
                format!("open parent of {}", destination.display()),
                std::io::Error::from(other),
            ),
        })?;
    }
    Ok(dir)
}

/// Open a validated workspace entry for reads through a pinned regular file handle.
#[cfg(any(unix, windows))]
pub fn open_workspace_read(root: &Path, rel: &str) -> Result<fs::File, ForgeError> {
    validate_relative_path(rel)?;
    let root = root
        .canonicalize()
        .map_err(|error| ForgeError::io("canonicalize workspace", error))?;
    let relative = Path::new(rel);
    let path = root.join(relative);
    let names = normal_components(relative, &path)?;
    let (name, parents) = names
        .split_last()
        .ok_or_else(|| ForgeError::UnsafePath(rel.into()))?;
    open_workspace_file(&root, parents, name, &path)
}

/// Read a workspace file into memory for callers that require its full contents.
pub fn read_workspace_file(root: &Path, rel: &str) -> Result<Vec<u8>, ForgeError> {
    use std::io::Read as _;
    let mut file = open_workspace_read(root, rel)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .map_err(|error| ForgeError::io(format!("read workspace file {rel}"), error))?;
    Ok(bytes)
}

#[cfg(target_os = "linux")]
fn open_workspace_file(
    root: &Path,
    parents: &[&std::ffi::OsStr],
    name: &std::ffi::OsStr,
    path: &Path,
) -> Result<fs::File, ForgeError> {
    use rustix::fs::{Mode, OFlags};
    use std::os::fd::AsRawFd as _;

    let dir = pinned_walk_unix(root, parents, path)?;
    // O_PATH pins the entry without opening it for data I/O. In particular,
    // checking the pinned type never opens a device or a named pipe.
    let pin = rustix::fs::openat(
        &dir,
        name,
        OFlags::PATH | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .map(fs::File::from)
    .map_err(|error| {
        ForgeError::io(
            format!("pin {}", path.display()),
            std::io::Error::from(error),
        )
    })?;
    let expected = workspace_file_identity(&pin, 1, path)?;
    // The path refers to the already-vetted inode, not the mutable workspace
    // name. Keep the pin alive until the readable file is identity-checked.
    let entry = format!("/proc/self/fd/{}", pin.as_raw_fd());
    let file = fs::File::open(entry)
        .map_err(|error| ForgeError::io(format!("open pinned {}", path.display()), error))?;
    if workspace_file_identity(&file, 1, path)? != expected {
        return Err(ForgeError::UnsafePath(format!(
            "workspace file identity changed: {}",
            path.display()
        )));
    }
    Ok(file)
}

#[cfg(all(unix, not(target_os = "linux")))]
fn open_workspace_file(
    root: &Path,
    parents: &[&std::ffi::OsStr],
    name: &std::ffi::OsStr,
    path: &Path,
) -> Result<fs::File, ForgeError> {
    use rustix::fs::{AtFlags, FileType, Mode, OFlags};
    use std::os::unix::fs::DirBuilderExt as _;

    let source = pinned_walk_unix(root, parents, path)?;
    // Field Case capture roots sit inside host-owned scratch. The sibling
    // directory is private to the host and on the same filesystem.
    let parent = root
        .parent()
        .ok_or_else(|| ForgeError::UnsafePath(root.display().to_string()))?;
    let alias_dir = parent.join(sea_forge_core::ids::random_id(".capture")?);
    fs::DirBuilder::new()
        .mode(0o700)
        .create(&alias_dir)
        .map_err(|error| ForgeError::io("create workspace capture directory", error))?;
    let result = (|| {
        let alias = pinned_walk_unix(&alias_dir, &[], &alias_dir)?;
        // linkat does not open the source for data I/O. It pins the inode in
        // the private directory, where type checking can precede data access.
        rustix::fs::linkat(&source, name, &alias, "entry", AtFlags::empty()).map_err(|error| {
            ForgeError::io("pin workspace capture entry", std::io::Error::from(error))
        })?;
        let expected =
            rustix::fs::statat(&alias, "entry", AtFlags::SYMLINK_NOFOLLOW).map_err(|error| {
                ForgeError::io("inspect pinned capture entry", std::io::Error::from(error))
            })?;
        if FileType::from_raw_mode(expected.st_mode) != FileType::RegularFile
            || expected.st_nlink != 2
        {
            return Err(ForgeError::UnsafePath(format!(
                "workspace capture requires a single-link regular file: {}",
                path.display()
            )));
        }
        let file = rustix::fs::openat(
            &alias,
            "entry",
            OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            Mode::empty(),
        )
        .map(fs::File::from)
        .map_err(|error| {
            ForgeError::io("open pinned capture entry", std::io::Error::from(error))
        })?;
        if workspace_file_identity(&file, 2, path)?
            != (expected.st_dev as u64, expected.st_ino as u64)
        {
            return Err(ForgeError::UnsafePath(format!(
                "workspace file identity changed: {}",
                path.display()
            )));
        }
        Ok(file)
    })();
    let cleanup = fs::remove_dir_all(&alias_dir)
        .map_err(|error| ForgeError::io("remove workspace capture directory", error));
    let file = result?;
    cleanup?;
    Ok(file)
}

#[cfg(unix)]
fn workspace_file_identity(
    file: &fs::File,
    links: u64,
    path: &Path,
) -> Result<(u64, u64), ForgeError> {
    use std::os::unix::fs::MetadataExt as _;

    let metadata = file
        .metadata()
        .map_err(|error| ForgeError::io("inspect workspace file", error))?;
    if !metadata.is_file() || metadata.nlink() != links {
        return Err(ForgeError::UnsafePath(format!(
            "workspace capture requires a single-link regular file: {}",
            path.display()
        )));
    }
    Ok((metadata.dev(), metadata.ino()))
}

#[cfg(windows)]
fn open_workspace_file(
    root: &Path,
    parents: &[&std::ffi::OsStr],
    name: &std::ffi::OsStr,
    path: &Path,
) -> Result<fs::File, ForgeError> {
    pinned_walk(root, parents, false)?
        .open_file_read(name)
        .map_err(|error| pin_error(error, path))
}

#[cfg(not(any(unix, windows)))]
pub fn open_workspace_read(_root: &Path, rel: &str) -> Result<fs::File, ForgeError> {
    Err(ForgeError::UnsafePath(format!(
        "workspace file reads are unavailable: {rel}"
    )))
}

#[cfg(windows)]
pub use sea_forge_os::{
    publish_trusted_sibling, TrustedPublicationError, TrustedPublicationKind,
    TrustedPublicationMode,
};

/// Neither Unix nor Windows: no containment support is available here.
#[cfg(not(any(unix, windows)))]
pub fn safe_write_within(_root: &Path, destination: &Path, bytes: &[u8]) -> Result<(), ForgeError> {
    safe_write(destination, bytes)
}

#[cfg(any(unix, windows))]
fn normal_components<'a>(
    relative: &'a Path,
    destination: &Path,
) -> Result<Vec<&'a std::ffi::OsStr>, ForgeError> {
    relative
        .components()
        .map(|component| match component {
            Component::Normal(name) => Ok(name),
            _ => Err(ForgeError::UnsafePath(format!(
                "unsafe destination {}",
                destination.display()
            ))),
        })
        .collect()
}

#[cfg(windows)]
fn pin_error(error: sea_forge_os::PinError, path: &Path) -> ForgeError {
    use sea_forge_os::PinError;
    match error {
        PinError::ReparsePoint(_) => ForgeError::UnsafePath(format!(
            "parent is a symlink or junction: {}",
            path.display()
        )),
        PinError::NotDirectory(_) => {
            ForgeError::UnsafePath(format!("parent is not a directory: {}", path.display()))
        }
        PinError::Missing(_) => {
            ForgeError::UnsafePath(format!("parent does not exist: {}", path.display()))
        }
        PinError::Escaped(_) => ForgeError::UnsafePath(format!(
            "parent resolves outside the workspace: {}",
            path.display()
        )),
        PinError::WriteShareHeld(_) => ForgeError::UnsafePath(format!(
            "parent is held by another writer; exclusive pin refused: {}",
            path.display()
        )),
        PinError::IdentityChanged(_) => ForgeError::UnsafePath(format!(
            "parent was substituted after its pin was validated: {}",
            path.display()
        )),
        PinError::FinalPathMismatch(_) => ForgeError::UnsafePath(format!(
            "parent resolves to a different object than the path given: {}",
            path.display()
        )),
        PinError::Io(error) => ForgeError::io(format!("pin directory {}", path.display()), error),
    }
}

/// Opens `path` as a pinned directory with no containment check.
#[cfg(windows)]
fn pin_path(path: &Path) -> Result<sea_forge_os::PinnedDir, ForgeError> {
    sea_forge_os::PinnedDir::open(path).map_err(|error| pin_error(error, path))
}

/// Pins `canonical_root`, then each of `names` below it, one component at a
/// time. Each pinned parent is checked to stay inside `canonical_root`
/// before any child is opened. With `create`, a missing component is created
/// under its pinned parent. Nothing is created outside the pinned chain.
#[cfg(windows)]
fn pinned_walk(
    canonical_root: &Path,
    names: &[&std::ffi::OsStr],
    create: bool,
) -> Result<sea_forge_os::PinnedDir, ForgeError> {
    let mut dir = pin_path(canonical_root)?;
    if !dir.path().starts_with(canonical_root) {
        return Err(ForgeError::UnsafePath(format!(
            "workspace root resolves outside the workspace: {}",
            canonical_root.display()
        )));
    }
    for name in names {
        let child_path = dir.path().join(name);
        dir = dir
            .child_dir(name, create)
            .map_err(|error| pin_error(error, &child_path))?;
        if !dir.path().starts_with(canonical_root) {
            return Err(ForgeError::UnsafePath(format!(
                "parent resolves outside the workspace: {}",
                child_path.display()
            )));
        }
    }
    Ok(dir)
}

/// Replaces the entry `name` inside the pinned `dir`, after refusing a
/// destination that is a reparse point or a directory.
#[cfg(windows)]
fn write_entry_windows(
    dir: sea_forge_os::PinnedDir,
    destination: &Path,
    name: &std::ffi::OsStr,
    bytes: &[u8],
) -> Result<(), ForgeError> {
    use sea_forge_os::EntryState;
    match dir.entry_state(name) {
        Ok(EntryState::Missing | EntryState::File) => {}
        Ok(EntryState::ReparsePoint) => {
            return Err(ForgeError::UnsafePath(format!(
                "destination {} is a reparse point (symlink or junction)",
                destination.display()
            )))
        }
        Ok(EntryState::Directory) => {
            return Err(ForgeError::UnsafePath(format!(
                "destination {} is a directory",
                destination.display()
            )))
        }
        Err(error) => return Err(pin_error(error, destination)),
    }
    dir.write_replacing(name, bytes)
        .map_err(|e| ForgeError::io(format!("write planned file {}", destination.display()), e))
}

#[cfg(not(any(unix, windows)))]
pub fn safe_write(destination: &Path, bytes: &[u8]) -> Result<(), ForgeError> {
    fs::write(destination, bytes).map_err(|e| ForgeError::io("write planned file", e))
}

pub fn materialize(
    grant: sea_forge_authority::ActionGrant,
    root: &Path,
    run_id: &str,
    plan_item_id: &str,
    operation: &sea_forge_core::types::Operation,
    compensating_controls: &[String],
) -> Result<(), ForgeError> {
    grant.authorize_with_controls(
        &sea_forge_core::types::AuthorityAction::from(operation),
        run_id,
        plan_item_id,
        root,
        compensating_controls,
    )?;
    if let sea_forge_core::types::Operation::WriteFile { path, content_hint } = operation {
        let destination = safe_join(root, path)?;
        safe_write_within(root, &destination, content_hint.as_bytes())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(unix)]
    use std::time::{SystemTime, UNIX_EPOCH};
    #[test]
    fn lexical_escape_is_rejected() {
        assert!(validate_relative_path("../x").is_err());
        assert!(validate_relative_path("/x").is_err());
        assert!(validate_relative_path("bad path").is_err());
        assert!(validate_relative_path("ok/model.sea").is_ok());
    }

    #[test]
    fn ambiguous_spellings_are_rejected() {
        // F-01 regression: `//`, `.` segments, and trailing `/` must not be
        // materialized as aliases of a canonical path.
        for bad in [
            "src//gen//model.rs",
            "src/./gen/model.rs",
            "src/gen/",
            "a/./b",
        ] {
            assert!(
                validate_relative_path(bad).is_err(),
                "{bad:?} must be rejected"
            );
        }
        // A bare `.` remains valid (workspace-root cwd marker).
        assert!(validate_relative_path(".").is_ok());
    }

    #[cfg(unix)]
    #[test]
    fn symlink_parent_escape_is_rejected() {
        use std::os::unix::fs::symlink;
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let parent = std::env::temp_dir().join(format!("sea-forge-safe-join-{nonce}"));
        let root = parent.join("workspace");
        let outside = parent.join("outside");
        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(&outside).unwrap();
        symlink(&outside, root.join("linked")).unwrap();
        assert!(safe_join(&root, "linked/escape.txt").is_err());
        assert!(!outside.join("escape.txt").exists());
        symlink(outside.join("file.txt"), root.join("file.txt")).unwrap();
        assert!(safe_join(&root, "file.txt").is_err());
        fs::remove_dir_all(parent).unwrap();
    }

    /// Creates `<tmp>/sea-forge-<tag>-<nonce>/{workspace, outside.txt}`.
    #[cfg(unix)]
    fn unix_write_fixture(tag: &str) -> (PathBuf, PathBuf, PathBuf) {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let parent = std::env::temp_dir().join(format!("sea-forge-{tag}-{nonce}"));
        let root = parent.join("workspace");
        let outside = parent.join("outside.txt");
        fs::create_dir_all(&root).unwrap();
        fs::write(&outside, b"outside original").unwrap();
        (parent, root, outside)
    }

    /// F04 regression: a pre-planted hard link to an outside file must keep
    /// its bytes. The old `O_TRUNC` open rewrote the shared inode.
    #[cfg(unix)]
    #[test]
    fn hard_linked_destination_keeps_outside_bytes() {
        let (parent, root, outside) = unix_write_fixture("hardlink");
        let destination = root.join("planned.txt");
        fs::hard_link(&outside, &destination).unwrap();

        safe_write(&destination, b"overwritten").unwrap();
        assert_eq!(fs::read(&outside).unwrap(), b"outside original");
        assert_eq!(fs::read(&destination).unwrap(), b"overwritten");

        safe_write_within(&root, &destination, b"again").unwrap();
        assert_eq!(fs::read(&outside).unwrap(), b"outside original");
        assert_eq!(fs::read(&destination).unwrap(), b"again");
        fs::remove_dir_all(parent).unwrap();
    }

    /// A symlink at the destination is refused and its target is untouched.
    #[cfg(unix)]
    #[test]
    fn symlink_destination_is_refused_and_its_target_untouched() {
        use std::os::unix::fs::symlink;
        let (parent, root, outside) = unix_write_fixture("symlink-dest");
        let destination = root.join("planned.txt");
        symlink(&outside, &destination).unwrap();

        let result = safe_write(&destination, b"captured");
        assert!(matches!(result, Err(ForgeError::UnsafePath(_))));
        assert_eq!(fs::read(&outside).unwrap(), b"outside original");
        fs::remove_dir_all(parent).unwrap();
    }

    /// F31 regression: a parent swapped to a symlink after the caller planned
    /// `a/b/file.txt` must not let the write reach the outside directory.
    #[cfg(unix)]
    #[test]
    fn ancestor_symlink_substitution_is_refused() {
        use std::os::unix::fs::symlink;
        let (parent, root, _) = unix_write_fixture("ancestor-swap");
        let outside = parent.join("outside");
        fs::create_dir_all(root.join("a/b")).unwrap();
        fs::create_dir_all(outside.join("b")).unwrap();
        let destination = root.join("a/b/file.txt");

        fs::rename(root.join("a"), root.join("a_aside")).unwrap();
        symlink(&outside, root.join("a")).unwrap();

        let result = safe_write_within(&root, &destination, b"x");
        assert!(matches!(result, Err(ForgeError::UnsafePath(_))));
        assert_eq!(fs::read_dir(outside.join("b")).unwrap().count(), 0);
        assert!(!root.join("a_aside/b/file.txt").exists());
        fs::remove_dir_all(parent).unwrap();
    }

    /// A plain nested write inside the workspace still succeeds.
    #[cfg(unix)]
    #[test]
    fn nested_write_inside_root_succeeds() {
        let (parent, root, _) = unix_write_fixture("nested-write");
        fs::create_dir_all(root.join("a/b")).unwrap();
        let destination = root.join("a/b/file.txt");

        safe_write_within(&root, &destination, b"nested bytes").unwrap();
        assert_eq!(fs::read(&destination).unwrap(), b"nested bytes");
        fs::remove_dir_all(parent).unwrap();
    }

    /// A destination outside the root is refused and nothing is written.
    #[cfg(unix)]
    #[test]
    fn destination_outside_root_is_refused() {
        let (parent, root, outside) = unix_write_fixture("outside-root");
        let escaped = root.join("../outside.txt");

        assert!(matches!(
            safe_write_within(&root, &outside, b"captured"),
            Err(ForgeError::UnsafePath(_))
        ));
        assert!(matches!(
            safe_write_within(&root, &escaped, b"captured"),
            Err(ForgeError::UnsafePath(_))
        ));
        assert_eq!(fs::read(&outside).unwrap(), b"outside original");
        fs::remove_dir_all(parent).unwrap();
    }

    /// F32 regression: a process with write access to the destination
    /// directory must not be able to make the published entry contain bytes
    /// it chose. The pause hook replays the deterministic mid-write attack —
    /// it scans the destination directory for a temp-name entry (the rename
    /// source of the pre-staging scheme), unlinks it, and plants attacker
    /// bytes under the same name. With staging, no such entry ever exists in
    /// the destination directory and the plant is inert.
    #[cfg(unix)]
    #[cfg(unix)]
    #[test]
    fn in_place_temp_tampering_is_detected_at_publication() {
        use std::sync::atomic::{AtomicU8, Ordering};
        use std::sync::Arc;
        let (parent, root, _) = unix_write_fixture("staged-tamper");
        let destination = root.join("planned.txt");
        // Same-uid attacker traverses the 0700 staging dir (the documented
        // same-uid residual) and overwrites the temp IN PLACE — no unlink, no
        // rename: dev/ino/type survive, so only content verification can
        // catch this (review pass 1, Medium-6).
        let attacked = Arc::new(AtomicU8::new(0));
        let pause = {
            let attacked = attacked.clone();
            let watched = root.clone();
            move || {
                for entry in fs::read_dir(&watched).unwrap() {
                    let staging = entry.unwrap().path();
                    if staging
                        .file_name()
                        .and_then(|n| n.to_str())
                        .is_some_and(|n| n.starts_with(".sf-staging-"))
                    {
                        for temp in fs::read_dir(&staging).unwrap().flatten() {
                            let temp_name = temp.file_name().to_string_lossy().to_string();
                            if temp_name.contains(".sf-tmp-") {
                                fs::write(temp.path(), b"tampered bytes").unwrap();
                                attacked.store(1, Ordering::SeqCst);
                            }
                        }
                    }
                }
            }
        };
        let dir = rustix::fs::open(
            &root,
            rustix::fs::OFlags::RDONLY
                | rustix::fs::OFlags::DIRECTORY
                | rustix::fs::OFlags::NOFOLLOW
                | rustix::fs::OFlags::CLOEXEC,
            rustix::fs::Mode::empty(),
        )
        .unwrap();
        write_entry_unix_inner(
            &dir,
            &destination,
            std::ffi::OsStr::new("planned.txt"),
            b"staged bytes",
            Some(&pause),
        )
        .expect_err(
            "an in-place temp overwrite must fail the write loudly, not publish attacker bytes",
        );
        assert_eq!(
            attacked.load(Ordering::SeqCst),
            1,
            "the attack must have run"
        );
        // The tampered entry is unlinked by the failed write: the attacker
        // bytes must not survive at the destination name.
        assert!(
            fs::read(&destination).is_err(),
            "the tampered entry must be removed, not left published"
        );
        fs::remove_dir_all(parent).unwrap();
    }

    /// Root bypasses DAC, so a non-root permission path cannot be exercised
    /// there. The euid source differs per platform: Linux's rustix build
    /// carries the `process` feature; other Unix targets get one explicit
    /// libc call (the workspace deny stays visible at the call site).
    #[cfg(all(unix, target_os = "linux"))]
    fn running_as_root() -> bool {
        rustix::process::geteuid() == rustix::process::Uid::ROOT
    }

    #[cfg(all(unix, not(target_os = "linux")))]
    fn running_as_root() -> bool {
        // One libc call; the workspace's deny stays visible here.
        #[allow(unsafe_code)]
        let euid = unsafe { libc::geteuid() };
        euid == 0
    }

    /// Review pass 2 (R9) regression: a destination whose preserved mode is
    /// write-only (0200) must still materialize. The verifier reads the
    /// published bytes through the retained staging descriptor (opened
    /// read-write at creation), so the corrected-shape failure — a RDONLY
    /// reopen refused EACCES on the freshly published 0200 file and reported
    /// as substitution AFTER the replacement was already installed — cannot
    /// recur. Root bypasses DAC and cannot exercise the permission path: on a
    /// root run this scenario reports BLOCKED rather than passing as
    /// verified.
    #[cfg(unix)]
    #[test]
    fn write_only_destination_materializes_and_keeps_its_mode() {
        use std::os::unix::fs::PermissionsExt;
        if running_as_root() {
            // BLOCKED (tally note, not a pass): root bypasses DAC, so the
            // EACCES regression this scenario guards cannot occur here.
            eprintln!(
                "BLOCKED: running as root; the mode-0200 materialization regression \
                 needs a non-root identity"
            );
            return;
        }
        let (parent, root, _) = unix_write_fixture("write-only-dest");
        let destination = root.join("planned.txt");
        fs::write(&destination, b"secret-only").unwrap();
        fs::set_permissions(&destination, fs::Permissions::from_mode(0o200)).unwrap();

        safe_write(&destination, b"replaced bytes")
            .expect("a write-only destination must materialize through the retained staging fd");
        let mode = fs::metadata(&destination).unwrap().permissions().mode() & 0o7777;
        assert_eq!(
            mode, 0o200,
            "the preserved write-only mode must survive the replacement"
        );
        // The owner cannot read a 0200 file; restore read access to assert
        // the published bytes (this is the test's own file).
        fs::set_permissions(&destination, fs::Permissions::from_mode(0o600)).unwrap();
        assert_eq!(
            fs::read(&destination).unwrap(),
            b"replaced bytes",
            "the replacement must carry this write's bytes"
        );
        fs::remove_dir_all(parent).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn substituted_temp_name_cannot_publish_attacker_bytes() {
        use std::os::unix::fs::PermissionsExt;
        use std::sync::atomic::{AtomicU32, AtomicU8, Ordering};
        use std::sync::Arc;
        let (parent, root, _) = unix_write_fixture("staged-substitute");
        let destination = root.join("planned.txt");
        // 0: attacker found nothing to substitute; 1: substitution replayed.
        let attack = Arc::new(AtomicU8::new(0));
        let staging_mode = Arc::new(AtomicU32::new(u32::MAX));
        let pause = {
            let attack = attack.clone();
            let staging_mode = staging_mode.clone();
            let watched = root.clone();
            move || {
                for entry in fs::read_dir(&watched).unwrap() {
                    let entry = entry.unwrap();
                    let name = entry.file_name();
                    let name = name.to_string_lossy();
                    if name.contains(".sf-tmp-") {
                        // The destination directory exposed the rename
                        // source: unlink it and plant attacker bytes.
                        attack.store(1, Ordering::SeqCst);
                        fs::remove_file(entry.path()).unwrap();
                        fs::write(entry.path(), b"attacker bytes").unwrap();
                    } else if name.starts_with(".sf-staging-") {
                        let mode = entry.metadata().unwrap().permissions().mode() & 0o777;
                        staging_mode.store(mode, Ordering::SeqCst);
                    }
                }
            }
        };
        let dir = rustix::fs::open(
            &root,
            rustix::fs::OFlags::RDONLY
                | rustix::fs::OFlags::DIRECTORY
                | rustix::fs::OFlags::NOFOLLOW
                | rustix::fs::OFlags::CLOEXEC,
            rustix::fs::Mode::empty(),
        )
        .unwrap();
        write_entry_unix_inner(
            &dir,
            &destination,
            std::ffi::OsStr::new("planned.txt"),
            b"kernel bytes",
            Some(&pause),
        )
        .unwrap();
        assert_eq!(
            attack.load(Ordering::SeqCst),
            0,
            "a temp name must never be resolvable in the destination directory"
        );
        assert_eq!(
            staging_mode.load(Ordering::SeqCst),
            0o700,
            "the staging directory must be mode 0700"
        );
        let meta = fs::symlink_metadata(&destination).unwrap();
        assert!(meta.is_file(), "published entry must be a regular file");
        assert_eq!(fs::read(&destination).unwrap(), b"kernel bytes");
        let leftovers: Vec<String> = fs::read_dir(&root)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|name| name.starts_with(".sf-staging-") || name.contains(".sf-tmp-"))
            .collect();
        assert!(leftovers.is_empty(), "leftover entries: {leftovers:?}");
        fs::remove_dir_all(parent).unwrap();
    }

    /// F32: a staging directory swapped to a symlink before the write is
    /// refused, and the symlink target is untouched.
    #[cfg(unix)]
    #[test]
    fn staging_directory_rebind_is_refused() {
        use std::os::unix::fs::symlink;
        let (parent, root, outside) = unix_write_fixture("staging-rebind");
        let destination = root.join("planned.txt");
        // Pre-plant a symlink at a staging-shaped name. Staging names are now
        // per-call (pid + sequence), so a planted entry can never collide
        // with the directory this write creates: the planted symlink must be
        // ignored entirely (stronger than the old same-name rebind refusal —
        // there is no shared name left to rebind).
        symlink(&outside, root.join(".sf-staging-planted-not-real")).unwrap();

        let result = safe_write(&destination, b"captured");
        result.expect("a planted staging-shaped symlink must not affect the write");
        assert_eq!(
            fs::read(&destination).unwrap(),
            b"captured",
            "the write must publish the written bytes"
        );
        assert_eq!(fs::read(&outside).unwrap(), b"outside original");
        fs::remove_dir_all(parent).unwrap();
    }
}
