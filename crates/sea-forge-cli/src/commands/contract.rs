//! `sea-forge contract init | freeze | show | verify`: freeze a contract into a directory the
//! improving agent cannot write (design section 4, DR-3, DR-4).
//!
//! The privileged boundary is the [`Privileged`] trait. Production uses [`RealHost`], which runs the
//! real `sudo`; tests inject a fake that records every call and never runs `sudo`.

use sea_forge_core::{
    contract::{self, Contract, ContractError, Scope, CONTRACT_ACCOUNT, MANIFEST_FILE},
    ForgeError,
};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

/// Everything the contract commands need from the host that is privileged or account-related.
pub trait Privileged {
    /// Run `sudo <args>`; `Ok(true)` when it exits 0. `quiet` silences its output (used for the
    /// `sudo -n true` probe, whose failure is the expected case).
    fn sudo(&self, args: &[&str], quiet: bool) -> io::Result<bool>;
    /// Whether the operating-system account exists (unprivileged lookup).
    fn account_exists(&self, name: &str) -> bool;
}

pub struct RealHost;

impl Privileged for RealHost {
    fn sudo(&self, args: &[&str], quiet: bool) -> io::Result<bool> {
        let mut cmd = Command::new("sudo");
        cmd.args(args);
        if quiet {
            cmd.stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
        }
        Ok(cmd.status()?.success())
    }

    fn account_exists(&self, name: &str) -> bool {
        contract::lookup_uid(name).is_some()
    }
}

fn input(message: impl Into<String>) -> ForgeError {
    ForgeError::Input(message.into())
}

fn contract_error(e: ContractError) -> ForgeError {
    input(e.to_string())
}

fn dir_for(root: &Path, scope: &Scope, id: &str) -> Result<PathBuf, ForgeError> {
    if !contract::valid_name(id) {
        return Err(input(format!("invalid contract id {id:?}")));
    }
    Ok(root.join(scope.dir_name()).join(id))
}

// ---- init -------------------------------------------------------------------------------------

/// Check that `sudo` asks for a password and print (never run) the commands that create the account
/// and directory. Returns an error when `sudo -n true` succeeds.
pub fn init(host: &dyn Privileged, root: &Path, out: &mut dyn Write) -> Result<(), ForgeError> {
    match host.sudo(&["-n", "true"], true) {
        Ok(true) => {
            return Err(input(
                "sudo must ask for a password: `sudo -n true` succeeded, so any agent running as \
                 this account could freeze a contract. Remove NOPASSWD for this account and retry.",
            ))
        }
        Ok(false) => {}
        Err(e) => return Err(ForgeError::io("run `sudo -n true`", e)),
    }
    let account = host.account_exists(CONTRACT_ACCOUNT);
    let root_exists = root.is_dir();
    let w = |e: io::Error| ForgeError::io("write init output", e);
    writeln!(out, "sudo asks for a password: ok").map_err(w)?;
    if account && root_exists {
        writeln!(
            out,
            "account {CONTRACT_ACCOUNT} and {} already exist: nothing to do",
            root.display()
        )
        .map_err(w)?;
        return Ok(());
    }
    writeln!(
        out,
        "Run these commands yourself (sea-forge runs nothing privileged here):"
    )
    .map_err(w)?;
    if !account {
        writeln!(
            out,
            "  sudo useradd --system --user-group --no-create-home --shell /usr/sbin/nologin {CONTRACT_ACCOUNT}"
        )
        .map_err(w)?;
    }
    if !root_exists {
        if let Some(parent) = root.parent().filter(|p| !p.is_dir()) {
            writeln!(
                out,
                "  sudo install -d -m 0755 -o root -g root {}",
                parent.display()
            )
            .map_err(w)?;
        }
        writeln!(
            out,
            "  sudo install -d -m 0755 -o {CONTRACT_ACCOUNT} -g {CONTRACT_ACCOUNT} {}",
            root.display()
        )
        .map_err(w)?;
    }
    Ok(())
}

// ---- freeze -----------------------------------------------------------------------------------

/// Clears the `sudo` credential cache when created and again when dropped, so no exit path (return,
/// error or panic) leaves a cached credential behind (DR-3).
struct CacheGuard<'a> {
    host: &'a dyn Privileged,
    done: bool,
}

impl<'a> CacheGuard<'a> {
    fn new(host: &'a dyn Privileged) -> Result<Self, ForgeError> {
        let guard = Self { host, done: false };
        match host.sudo(&["-k"], true) {
            Ok(true) => Ok(guard),
            _ => Err(input(
                "cannot clear the sudo credential cache (`sudo -k` failed)",
            )),
        }
    }

    fn finish(mut self) -> Result<(), ForgeError> {
        self.done = true;
        match self.host.sudo(&["-k"], true) {
            Ok(true) => Ok(()),
            _ => Err(input(
                "cannot clear the sudo credential cache (`sudo -k` failed)",
            )),
        }
    }
}

impl Drop for CacheGuard<'_> {
    fn drop(&mut self) {
        if !self.done {
            let _ = self.host.sudo(&["-k"], true);
        }
    }
}

/// Freeze `draft` into `<root>/<scope>/<id>/` as the contract account and return `contract:<sha256>`.
pub fn freeze(
    host: &dyn Privileged,
    root: &Path,
    draft: &Path,
    scope: &str,
    id: Option<&str>,
) -> Result<String, ForgeError> {
    let guard = CacheGuard::new(host)?;
    let result = freeze_inner(host, root, draft, scope, id);
    let cleared = guard.finish();
    let reference = result?;
    cleared?;
    Ok(reference)
}

fn freeze_inner(
    host: &dyn Privileged,
    root: &Path,
    draft: &Path,
    scope: &str,
    id: Option<&str>,
) -> Result<String, ForgeError> {
    let scope = Scope::parse(scope).map_err(contract_error)?;
    let draft = fs::canonicalize(draft)
        .map_err(|e| ForgeError::io(format!("resolve draft {}", draft.display()), e))?;
    let id = match id {
        Some(i) => i.to_string(),
        None => draft
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .ok_or_else(|| input("cannot derive a contract id; pass --id"))?,
    };
    let dest = dir_for(root, &scope, &id)?;

    // Stage a copy under the id's name: what is validated and hashed is what is installed.
    let stage_root = make_stage_root()?;
    let _cleanup = RemoveOnDrop(stage_root.clone());
    let stage = stage_root.join(&id);
    stage_copy(&draft, &stage)?;
    let contract: Contract =
        contract::load_contract(&stage, scope.clone()).map_err(contract_error)?;
    contract.check_freezable().map_err(contract_error)?;
    let manifest = contract::manifest(&stage).map_err(contract_error)?;
    let text = manifest.text();
    let digest = manifest.digest();
    write_world_readable(&stage.join(MANIFEST_FILE), text.as_bytes())?;

    if !root.is_dir() {
        return Err(input(format!(
            "contracts root {} does not exist; run `sea-forge contract init`",
            root.display()
        )));
    }
    if fs::symlink_metadata(&dest).is_ok() {
        return Err(input(format!(
            "contract {id} already exists in scope {scope}; a frozen contract is never changed, freeze a new id"
        )));
    }

    let installed = install_all(host, root, &scope, &dest, &stage, &contract);
    let verified = installed.and_then(|()| {
        let got = contract::verify_frozen(&dest, None).map_err(contract_error)?;
        if got == digest {
            Ok(())
        } else {
            Err(input("installed files differ from the staged contract"))
        }
    });
    if let Err(e) = verified {
        // Never leave a half-frozen id behind. Best effort; path components are validated.
        let _ = host.sudo(
            &["-u", CONTRACT_ACCOUNT, "rm", "-rf", &dest.to_string_lossy()],
            false,
        );
        return Err(e);
    }
    Ok(contract::contract_ref(&digest))
}

/// Freeze the decision-class policy: `draft` holds exactly `decision-classes.md`. It is validated with the
/// loader's own parser (an unknown condition or blast radius is refused), staged, hashed and installed as
/// `godspeed-contracts` into `<root>/policy/`. Returns `contract:<sha256>`, the digest every automatic
/// decision records. An existing policy is never replaced here: remove it as the contracts account first.
pub fn freeze_policy(
    host: &dyn Privileged,
    root: &Path,
    draft: &Path,
) -> Result<String, ForgeError> {
    let guard = CacheGuard::new(host)?;
    let result = freeze_policy_inner(host, root, draft);
    let cleared = guard.finish();
    let reference = result?;
    cleared?;
    Ok(reference)
}

fn freeze_policy_inner(
    host: &dyn Privileged,
    root: &Path,
    draft: &Path,
) -> Result<String, ForgeError> {
    use sea_forge_authority::decision_class::{parse_rows, POLICY_DIR, POLICY_FILE};
    let draft = fs::canonicalize(draft)
        .map_err(|e| ForgeError::io(format!("resolve draft {}", draft.display()), e))?;
    let man = contract::manifest(&draft).map_err(contract_error)?;
    if man.entries.len() != 1 || man.entries[0].0 != POLICY_FILE {
        return Err(input(format!(
            "a policy draft holds exactly {POLICY_FILE} and nothing else"
        )));
    }
    let text = fs::read_to_string(draft.join(POLICY_FILE))
        .map_err(|e| ForgeError::io(format!("read {POLICY_FILE}"), e))?;
    parse_rows(&text).map_err(contract_error)?;
    let dest = root.join(POLICY_DIR);
    if !root.is_dir() {
        return Err(input(format!(
            "contracts root {} does not exist; run `sea-forge contract init`",
            root.display()
        )));
    }
    if fs::symlink_metadata(&dest).is_ok() {
        return Err(input(format!(
            "{} already exists; remove it as {CONTRACT_ACCOUNT} before freezing a new policy",
            dest.display()
        )));
    }
    let stage_root = make_stage_root()?;
    let _cleanup = RemoveOnDrop(stage_root.clone());
    let stage = stage_root.join(POLICY_DIR);
    stage_copy(&draft, &stage)?;
    let manifest = contract::manifest(&stage).map_err(contract_error)?;
    let digest = manifest.digest();
    write_world_readable(&stage.join(MANIFEST_FILE), manifest.text().as_bytes())?;

    let s = |p: &Path| p.to_string_lossy().into_owned();
    let run = |args: &[&str]| -> Result<(), ForgeError> {
        match host.sudo(args, false) {
            Ok(true) => Ok(()),
            Ok(false) => Err(input(format!("`sudo {}` failed", args.join(" ")))),
            Err(e) => Err(ForgeError::io("run sudo", e)),
        }
    };
    let installed = run(&[
        "-u",
        CONTRACT_ACCOUNT,
        "install",
        "-d",
        "-m",
        "0755",
        &s(&dest),
    ])
    .and_then(|()| {
        for name in [POLICY_FILE, MANIFEST_FILE] {
            run(&[
                "-u",
                CONTRACT_ACCOUNT,
                "install",
                "-m",
                "0644",
                &s(&stage.join(name)),
                &s(&dest.join(name)),
            ])?;
        }
        Ok(())
    })
    .and_then(|()| {
        let got = contract::verify_frozen(&dest, None).map_err(contract_error)?;
        if got == digest {
            Ok(())
        } else {
            Err(input("installed files differ from the staged policy"))
        }
    });
    if let Err(e) = installed {
        let _ = host.sudo(
            &["-u", CONTRACT_ACCOUNT, "rm", "-rf", &dest.to_string_lossy()],
            false,
        );
        return Err(e);
    }
    Ok(contract::contract_ref(&digest))
}

fn install_all(
    host: &dyn Privileged,
    root: &Path,
    scope: &Scope,
    dest: &Path,
    stage: &Path,
    contract: &Contract,
) -> Result<(), ForgeError> {
    let run = |args: &[&str]| -> Result<(), ForgeError> {
        match host.sudo(args, false) {
            Ok(true) => Ok(()),
            Ok(false) => Err(input(format!("`sudo {}` failed", args.join(" ")))),
            Err(e) => Err(ForgeError::io("run sudo", e)),
        }
    };
    let s = |p: &Path| p.to_string_lossy().into_owned();
    let scope_dir = root.join(scope.dir_name());
    run(&[
        "-u",
        CONTRACT_ACCOUNT,
        "install",
        "-d",
        "-m",
        "0755",
        &s(&scope_dir),
    ])?;
    run(&[
        "-u",
        CONTRACT_ACCOUNT,
        "install",
        "-d",
        "-m",
        "0755",
        &s(dest),
    ])?;
    for name in contract
        .files
        .iter()
        .map(String::as_str)
        .chain([MANIFEST_FILE])
    {
        run(&[
            "-u",
            CONTRACT_ACCOUNT,
            "install",
            "-m",
            "0644",
            &s(&stage.join(name)),
            &s(&dest.join(name)),
        ])?;
    }
    Ok(())
}

fn make_stage_root() -> Result<PathBuf, ForgeError> {
    // The clock alone is not unique (macOS resolves microseconds, and freezes can run in parallel
    // in one process), and anyone can pre-create a guessable name in the temp dir. `create_dir`
    // never reuses an existing directory; a per-process counter plus a bounded retry on
    // `AlreadyExists` finds a fresh one.
    static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    const ATTEMPTS: usize = 64;
    let mut last = None;
    for _ in 0..ATTEMPTS {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let p = std::env::temp_dir().join(format!(
            "sea-forge-contract-{}-{nanos}-{seq}",
            std::process::id()
        ));
        match fs::create_dir(&p) {
            Ok(()) => {
                set_mode(&p, 0o755)?;
                return Ok(p);
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => last = Some(e),
            Err(e) => return Err(ForgeError::io("create staging directory", e)),
        }
    }
    Err(ForgeError::io(
        "create staging directory",
        last.unwrap_or_else(|| io::Error::from(io::ErrorKind::AlreadyExists)),
    ))
}

struct RemoveOnDrop(PathBuf);
impl Drop for RemoveOnDrop {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn stage_copy(draft: &Path, stage: &Path) -> Result<(), ForgeError> {
    let man = contract::manifest(draft).map_err(contract_error)?; // refuses symlinks and subdirectories
    fs::create_dir(stage).map_err(|e| ForgeError::io("create staging directory", e))?;
    set_mode(stage, 0o755)?;
    for (name, _) in man.entries {
        let bytes = fs::read(draft.join(&name))
            .map_err(|e| ForgeError::io(format!("read draft file {name}"), e))?;
        write_world_readable(&stage.join(&name), &bytes)?;
    }
    Ok(())
}

fn write_world_readable(path: &Path, bytes: &[u8]) -> Result<(), ForgeError> {
    fs::write(path, bytes).map_err(|e| ForgeError::io(format!("write {}", path.display()), e))?;
    set_mode(path, 0o644)
}

#[cfg(unix)]
fn set_mode(path: &Path, mode: u32) -> Result<(), ForgeError> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(mode))
        .map_err(|e| ForgeError::io(format!("chmod {}", path.display()), e))
}

#[cfg(not(unix))]
fn set_mode(_: &Path, _: u32) -> Result<(), ForgeError> {
    Ok(())
}

// ---- show / verify ----------------------------------------------------------------------------

/// The parsed contract with its digest and file owners, as JSON. Fails if the directory does not
/// match its manifest.
pub fn show_json(root: &Path, id: &str, scope: &str) -> Result<serde_json::Value, ForgeError> {
    let scope = Scope::parse(scope).map_err(contract_error)?;
    let dir = dir_for(root, &scope, id)?;
    let digest = contract::verify_frozen(&dir, None).map_err(contract_error)?;
    let loaded = contract::load_contract(&dir, scope).map_err(contract_error)?;
    let files = contract::file_owners(&dir).map_err(contract_error)?;
    // Rows come from the files the digest was just verified against, so a reader needs no copy.
    let rows = |name: &str| -> Result<Vec<_>, ForgeError> {
        let text = std::fs::read_to_string(dir.join(name))
            .map_err(|e| ForgeError::io(format!("read {name}"), e))?;
        Ok(contract::parse_list_file(&text)
            .map_err(contract_error)?
            .rows)
    };
    Ok(serde_json::json!({
        "contract_ref": contract::contract_ref(&digest),
        "sha256": digest,
        "contract": loaded,
        "files": files,
        "tasks": rows(contract::TASKS_FILE)?,
        "regression": rows(contract::REGRESSION_FILE)?,
    }))
}

pub fn show(
    root: &Path,
    id: &str,
    scope: &str,
    json: bool,
    out: &mut dyn Write,
) -> Result<(), ForgeError> {
    let value = show_json(root, id, scope)?;
    let w = |e: io::Error| ForgeError::io("write output", e);
    if json {
        writeln!(out, "{}", serde_json::to_string_pretty(&value)?).map_err(w)
    } else {
        let c = &value["contract"];
        writeln!(
            out,
            "{}  scope {}  {} claims  {} tasks",
            value["contract_ref"].as_str().unwrap_or_default(),
            c["scope"].as_str().unwrap_or_default(),
            c["criteria"].as_array().map_or(0, Vec::len),
            c["task_rows"]
        )
        .map_err(w)
    }
}

/// Recompute the digest and check that every file belongs to `expected_owner` and is not writable by
/// others. Returns `contract:<sha256>`.
pub fn verify(
    root: &Path,
    id: &str,
    scope: &str,
    expected_owner: Option<u32>,
) -> Result<String, ForgeError> {
    let scope = Scope::parse(scope).map_err(contract_error)?;
    let dir = dir_for(root, &scope, id)?;
    let digest = contract::verify_frozen(&dir, expected_owner).map_err(contract_error)?;
    contract::load_contract(&dir, scope).map_err(contract_error)?;
    Ok(contract::contract_ref(&digest))
}

/// The contract account's uid, or an error when the account does not exist.
pub fn contract_account_uid() -> Result<u32, ForgeError> {
    contract::lookup_uid(CONTRACT_ACCOUNT).ok_or_else(|| {
        input(format!(
            "account {CONTRACT_ACCOUNT} does not exist; run `sea-forge contract init`"
        ))
    })
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use sea_forge_core::contract::*;
    use std::cell::RefCell;
    use std::os::unix::fs::MetadataExt;

    #[derive(Default)]
    struct Fake {
        calls: RefCell<Vec<String>>,
        nopasswd: bool,
        account: bool,
        fail_install: bool,
    }

    impl Privileged for Fake {
        fn sudo(&self, args: &[&str], _quiet: bool) -> io::Result<bool> {
            self.calls.borrow_mut().push(args.join(" "));
            Ok(match args {
                ["-n", "true"] => self.nopasswd,
                ["-k"] => true,
                ["-u", _, cmd, rest @ ..] => {
                    if self.fail_install && *cmd == "install" && rest.len() == 4 {
                        return Ok(false);
                    }
                    // Stand-in for sudo -u: run the command as the current user (temp root only).
                    Command::new(cmd).args(rest).status()?.success()
                }
                _ => false,
            })
        }
        fn account_exists(&self, _: &str) -> bool {
            self.account
        }
    }

    fn assert_k_brackets(fake: &Fake) {
        let calls = fake.calls.borrow();
        assert_eq!(calls.first().map(String::as_str), Some("-k"), "{calls:?}");
        assert_eq!(calls.last().map(String::as_str), Some("-k"), "{calls:?}");
        assert!(calls.len() >= 2);
    }

    fn table(kind: &str, extra: &str, header: &str, rows: &[String]) -> String {
        let sep = vec!["---"; header.split('|').count()].join("|");
        let body: String = rows.iter().map(|r| format!("| {r} |\n")).collect();
        format!(
            "---\ntype: {kind}\n{extra}---\n| {} |\n|{sep}|\n{body}",
            header.replace('|', " | ")
        )
    }

    fn draft(dir: &Path, tasks: usize, claims: bool) {
        fs::create_dir_all(dir).unwrap();
        let rows = if claims {
            vec!["C1 | s | yes | empirical | static_ratio(max=0.90) | e".to_string()]
        } else {
            vec![]
        };
        fs::write(
            dir.join(CRITERIA_FILE),
            table(
                TYPE_CRITERIA,
                "contract_version: 1\n",
                "claim_id|statement|mandatory|ground|rule|evidence",
                &rows,
            ),
        )
        .unwrap();
        let t: Vec<String> = (0..tasks).map(|i| format!("T{i} | c{i}")).collect();
        fs::write(
            dir.join(TASKS_FILE),
            table(TYPE_TASKS, "", "task_id|input", &t),
        )
        .unwrap();
        fs::write(
            dir.join(REGRESSION_FILE),
            table(TYPE_REGRESSION, "", "task_id|input", &["R | x".into()]),
        )
        .unwrap();
        fs::write(
            dir.join(PREDICTION_FILE),
            table(TYPE_PREDICTION, "", "claim_id|p", &["C1 | y".into()]),
        )
        .unwrap();
    }

    struct Env {
        _tmp: tempfile::TempDir,
        root: PathBuf,
        draft: PathBuf,
    }

    fn env(tasks: usize, claims: bool) -> Env {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("contracts");
        fs::create_dir(&root).unwrap();
        let draft_dir = tmp.path().join("draft-one");
        draft(&draft_dir, tasks, claims);
        Env {
            root,
            draft: draft_dir,
            _tmp: tmp,
        }
    }

    #[test]
    fn init_refuses_when_sudo_needs_no_password_and_prints_otherwise() {
        let e = env(30, true);
        let fake = Fake {
            nopasswd: true,
            ..Default::default()
        };
        let mut out = Vec::new();
        let err = init(&fake, &e.root, &mut out).unwrap_err().to_string();
        assert!(err.contains("sudo must ask for a password"));
        assert!(out.is_empty());
        assert_eq!(fake.calls.borrow().as_slice(), ["-n true"]);

        let fake = Fake::default();
        let missing = e.root.join("nope").join("contracts");
        let mut out = Vec::new();
        init(&fake, &missing, &mut out).unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains("useradd") && text.contains(CONTRACT_ACCOUNT));
        assert!(text.contains(&missing.display().to_string()));
        // Only the probe ran; the printed commands were not run.
        assert_eq!(fake.calls.borrow().as_slice(), ["-n true"]);
    }

    #[test]
    fn freeze_policy_validates_installs_and_refuses_a_second() {
        let e = env(30, true);
        let pd = e._tmp.path().join("pol");
        fs::create_dir_all(&pd).unwrap();
        let file = "---\ntype: godspeed-decision-classes\n---\n\n| operation | blast_radius | automatic_when | owner_when |\n|---|---|---|---|\n| test_addition | contained | ci_green | never |\n";
        fs::write(pd.join("decision-classes.md"), file).unwrap();
        let fake = Fake::default();
        let r = freeze_policy(&fake, &e.root, &pd).unwrap();
        assert!(r.starts_with("contract:"));
        assert_k_brackets(&fake);
        assert!(e.root.join("policy/MANIFEST.sha256").is_file());
        let me = fs::metadata(&e.root).unwrap().uid();
        let loaded =
            sea_forge_authority::decision_class::DecisionClassPolicy::load_in(&e.root, me).unwrap();
        assert_eq!(format!("contract:{}", loaded.digest), r);
        let fake2 = Fake::default();
        let err = freeze_policy(&fake2, &e.root, &pd).unwrap_err().to_string();
        assert!(err.contains("already exists"), "{err}");
        assert_k_brackets(&fake2);

        // An unknown condition is refused before anything is installed.
        let bad = e._tmp.path().join("bad");
        fs::create_dir_all(&bad).unwrap();
        fs::write(
            bad.join("decision-classes.md"),
            file.replace("ci_green", "vibes"),
        )
        .unwrap();
        let e2 = env(30, true);
        let fake3 = Fake::default();
        let err = freeze_policy(&fake3, &e2.root, &bad)
            .unwrap_err()
            .to_string();
        assert!(err.contains("unknown condition"), "{err}");
        assert_eq!(fake3.calls.borrow().len(), 2);
    }

    #[test]
    fn freeze_succeeds_and_verifies() {
        let e = env(30, true);
        let fake = Fake::default();
        let r = freeze(&fake, &e.root, &e.draft, "owner", None).unwrap();
        assert!(r.starts_with("contract:") && r.len() == "contract:".len() + 64);
        assert_k_brackets(&fake);
        let me = fs::metadata(&e.root).unwrap().uid();
        assert_eq!(verify(&e.root, "draft-one", "owner", Some(me)).unwrap(), r);
        let v = show_json(&e.root, "draft-one", "owner").unwrap();
        assert_eq!(v["contract_ref"], r.as_str());
        assert_eq!(v["contract"]["criteria"][0]["claim_id"], "C1");
        // Rows are returned keyed by column name, beside the counts.
        assert_eq!(v["contract"]["task_rows"], 30);
        assert_eq!(v["tasks"].as_array().unwrap().len(), 30);
        assert_eq!(
            v["tasks"][3],
            serde_json::json!({"task_id": "T3", "input": "c3"})
        );
        assert_eq!(
            v["regression"],
            serde_json::json!([{"task_id": "R", "input": "x"}])
        );
        // Nothing from the stage is left behind in the manifest and root holds the contract.
        assert!(e.root.join("owner/draft-one").join(MANIFEST_FILE).is_file());
        // A second freeze of the same id is refused.
        let fake2 = Fake::default();
        let err = freeze(&fake2, &e.root, &e.draft, "owner", None)
            .unwrap_err()
            .to_string();
        assert!(err.contains("already exists"), "{err}");
        assert_k_brackets(&fake2);
        assert_eq!(
            fake2.calls.borrow().len(),
            2,
            "no install ran for an existing id"
        );
    }

    #[test]
    fn freeze_refusals_still_bracket_with_sudo_k() {
        for (tasks, claims, scope, want) in [
            (29, true, "owner", "29"),
            (30, false, "owner", "no claims"),
            (30, true, "client:acme", "client_scope_unavailable"),
            (30, true, "team", "unknown scope"),
        ] {
            let e = env(tasks, claims);
            let fake = Fake::default();
            let err = freeze(&fake, &e.root, &e.draft, scope, None)
                .unwrap_err()
                .to_string();
            assert!(err.contains(want), "{err}");
            assert_k_brackets(&fake);
            assert_eq!(fake.calls.borrow().len(), 2, "{:?}", fake.calls.borrow());
            assert!(fs::read_dir(&e.root).unwrap().next().is_none());
        }
    }

    #[test]
    fn freeze_failure_midway_cleans_up_and_brackets() {
        let e = env(30, true);
        let fake = Fake {
            fail_install: true,
            ..Default::default()
        };
        assert!(freeze(&fake, &e.root, &e.draft, "owner", None).is_err());
        assert_k_brackets(&fake);
        assert!(!e.root.join("owner/draft-one").exists());
    }

    #[test]
    fn verify_detects_tamper_and_wrong_owner() {
        let e = env(30, true);
        freeze(&Fake::default(), &e.root, &e.draft, "owner", Some("id-2")).unwrap();
        let me = fs::metadata(&e.root).unwrap().uid();
        assert!(verify(&e.root, "id-2", "owner", Some(me.wrapping_add(1))).is_err());
        let f = e.root.join("owner/id-2").join(TASKS_FILE);
        let mut text = fs::read_to_string(&f).unwrap();
        text.push('x');
        fs::write(&f, text).unwrap();
        let err = verify(&e.root, "id-2", "owner", None)
            .unwrap_err()
            .to_string();
        assert!(err.contains("contract_digest_mismatch"));
    }

    #[test]
    fn freeze_refuses_symlink_in_draft() {
        let e = env(30, true);
        std::os::unix::fs::symlink("/etc/hostname", e.draft.join("extra")).unwrap();
        let fake = Fake::default();
        assert!(freeze(&fake, &e.root, &e.draft, "owner", None).is_err());
        assert_k_brackets(&fake);
    }
}
