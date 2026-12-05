//! Frozen improvement contracts: the list-file parser, the per-file manifest and the contract digest.
//!
//! One parser and one digest for the CLI (`sea-forge contract ...`), the authority (which binds
//! `contract:<sha256>` at allow) and the runner (through `contract show --json`). Pure library: it
//! reads files and hashes them; it never writes and never runs a privileged command.
//!
//! A contract directory holds `criteria.md`, `tasks.md`, `regression.md`, `prediction.md` (list
//! files) and `MANIFEST.sha256`. `contract:<sha256>` is the SHA-256 of the manifest text.

use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt, fs, io,
    path::{Path, PathBuf},
};

/// Operating-system account that owns every frozen contract file.
pub const CONTRACT_ACCOUNT: &str = "godspeed-contracts";
/// Default contracts root. Overridable by [`CONTRACTS_ROOT_ENV`] only in builds with the
/// `contract-test-overrides` feature (tests); every other build always uses this path.
pub const DEFAULT_CONTRACTS_ROOT: &str = "/var/lib/godspeed/contracts";
pub const CONTRACTS_ROOT_ENV: &str = "SEA_FORGE_CONTRACTS_ROOT";
pub const MANIFEST_FILE: &str = "MANIFEST.sha256";
pub const CRITERIA_FILE: &str = "criteria.md";
pub const TASKS_FILE: &str = "tasks.md";
pub const REGRESSION_FILE: &str = "regression.md";
pub const PREDICTION_FILE: &str = "prediction.md";
/// Fewer task rows than this cannot be frozen (design section 4, "Fewer than 30 qualifying tasks").
pub const MIN_TASK_ROWS: usize = 30;
pub const CONTRACT_VERSION: &str = "1";

pub const TYPE_CRITERIA: &str = "godspeed-contract-criteria";
pub const TYPE_TASKS: &str = "godspeed-contract-tasks";
pub const TYPE_REGRESSION: &str = "godspeed-contract-regression";
pub const TYPE_PREDICTION: &str = "godspeed-contract-prediction";

pub fn contracts_root() -> PathBuf {
    #[cfg(feature = "contract-test-overrides")]
    if let Some(root) = std::env::var_os(CONTRACTS_ROOT_ENV) {
        return PathBuf::from(root);
    }
    PathBuf::from(DEFAULT_CONTRACTS_ROOT)
}

#[cfg(all(test, not(feature = "contract-test-overrides")))]
mod no_override_tests {
    /// Compiled only without the feature (a plain build never has it): the environment cannot move the root.
    #[test]
    fn the_root_ignores_the_environment() {
        std::env::set_var(super::CONTRACTS_ROOT_ENV, "/tmp/agent-wrote-this");
        assert_eq!(
            super::contracts_root(),
            std::path::PathBuf::from(super::DEFAULT_CONTRACTS_ROOT)
        );
    }
}

#[derive(Debug)]
pub enum ContractError {
    /// Parse or validation failure; the message names the file and line where known.
    Invalid(String),
    /// A symlink, subdirectory or other non-regular entry inside a contract directory.
    NotRegular(String),
    /// Recomputed digest, manifest or ownership does not match the frozen contract.
    Mismatch(String),
    Io {
        context: String,
        source: io::Error,
    },
}

impl ContractError {
    fn invalid(message: impl Into<String>) -> Self {
        Self::Invalid(message.into())
    }
    fn io(context: impl Into<String>, source: io::Error) -> Self {
        Self::Io {
            context: context.into(),
            source,
        }
    }
}

impl fmt::Display for ContractError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(m) | Self::NotRegular(m) | Self::Mismatch(m) => f.write_str(m),
            Self::Io { context, source } => write!(f, "{context}: {source}"),
        }
    }
}

impl std::error::Error for ContractError {}

// ---------------------------------------------------------------------------------------------
// Scope (DR-5)
// ---------------------------------------------------------------------------------------------

/// `owner`, `global` or `client:<id>`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Scope {
    Owner,
    Global,
    Client(String),
}

impl Scope {
    pub fn parse(text: &str) -> Result<Self, ContractError> {
        match text {
            "owner" => Ok(Self::Owner),
            "global" => Ok(Self::Global),
            _ => match text.strip_prefix("client:") {
                Some(id) if valid_name(id) => Ok(Self::Client(id.to_string())),
                _ => Err(ContractError::invalid(format!(
                    "unknown scope {text:?}: expected owner, global or client:<id>"
                ))),
            },
        }
    }

    /// Directory name under the contracts root (`client:<id>` becomes `client-<id>`).
    pub fn dir_name(&self) -> String {
        match self {
            Self::Owner => "owner".into(),
            Self::Global => "global".into(),
            Self::Client(id) => format!("client-{id}"),
        }
    }
}

impl fmt::Display for Scope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Owner => f.write_str("owner"),
            Self::Global => f.write_str("global"),
            Self::Client(id) => write!(f, "client:{id}"),
        }
    }
}

impl Serialize for Scope {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}

impl<'de> serde::Deserialize<'de> for Scope {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let text = <String as serde::Deserialize>::deserialize(d)?;
        Scope::parse(&text).map_err(serde::de::Error::custom)
    }
}

/// A sha256 as 64 hex digits, either case. Callers lowercase it before comparing or recording.
pub fn is_sha256_hex(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|b| b.is_ascii_hexdigit())
}

/// A single path component: ASCII letters, digits, `.`, `_`, `-`; no leading dot.
pub fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 128
        && !name.starts_with('.')
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

// ---------------------------------------------------------------------------------------------
// List file
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListFile {
    /// Frontmatter `type:`.
    pub kind: String,
    /// Other scalar frontmatter keys.
    pub meta: BTreeMap<String, String>,
    pub headers: Vec<String>,
    /// Rows as header-to-cell maps.
    pub rows: Vec<BTreeMap<String, String>>,
}

type RawTable = (Vec<String>, Vec<BTreeMap<String, String>>);

/// Parse Markdown with a `---` frontmatter holding `type:` plus scalar keys, and exactly one pipe table.
pub fn parse_list_file(text: &str) -> Result<ListFile, ContractError> {
    let lines: Vec<&str> = text.lines().collect();
    let mut i = 0;
    if lines.first().map(|l| l.trim_end()) != Some("---") {
        return Err(ContractError::invalid(
            "missing frontmatter (`---` on line 1)",
        ));
    }
    i += 1;
    let mut meta = BTreeMap::new();
    loop {
        let Some(line) = lines.get(i) else {
            return Err(ContractError::invalid("unterminated frontmatter"));
        };
        i += 1;
        if line.trim_end() == "---" {
            break;
        }
        if line.trim().is_empty() {
            continue;
        }
        let Some((k, v)) = line.split_once(':') else {
            return Err(ContractError::invalid(format!(
                "line {i}: frontmatter line is not `key: value`"
            )));
        };
        let (k, v) = (k.trim(), v.trim());
        if k.is_empty() || meta.insert(k.to_string(), v.to_string()).is_some() {
            return Err(ContractError::invalid(format!(
                "line {i}: empty or duplicate frontmatter key {k:?}"
            )));
        }
    }
    let kind = match meta.remove("type") {
        Some(t) if !t.is_empty() => t,
        _ => return Err(ContractError::invalid("frontmatter has no `type:`")),
    };

    let mut table: Option<RawTable> = None;
    let mut in_table = false;
    let mut line_in_table = 0usize;
    while i < lines.len() {
        let line = lines[i].trim();
        i += 1;
        if !line.starts_with('|') {
            if in_table {
                in_table = false;
            }
            continue;
        }
        let cells = split_row(line, i)?;
        if !in_table {
            if table.is_some() {
                return Err(ContractError::invalid(format!(
                    "line {i}: a second table; a list file holds exactly one"
                )));
            }
            in_table = true;
            line_in_table = 0;
            let mut seen = BTreeSet::new();
            if cells
                .iter()
                .any(|c| c.is_empty() || !seen.insert(c.clone()))
            {
                return Err(ContractError::invalid(format!(
                    "line {i}: header has an empty or duplicate column name"
                )));
            }
            table = Some((cells, Vec::new()));
            continue;
        }
        line_in_table += 1;
        let (headers, rows) = table.as_mut().expect("table open");
        if line_in_table == 1 {
            let ok = cells.len() == headers.len()
                && cells
                    .iter()
                    .all(|c| !c.is_empty() && c.chars().all(|ch| matches!(ch, '-' | ':' | ' ')));
            if !ok {
                return Err(ContractError::invalid(format!(
                    "line {i}: expected the `|---|` separator row"
                )));
            }
            continue;
        }
        if cells.len() != headers.len() {
            return Err(ContractError::invalid(format!(
                "line {i}: ragged row: {} cells, header has {}",
                cells.len(),
                headers.len()
            )));
        }
        rows.push(headers.iter().cloned().zip(cells).collect());
    }
    let Some((headers, rows)) = table else {
        return Err(ContractError::invalid("no table"));
    };
    Ok(ListFile {
        kind,
        meta,
        headers,
        rows,
    })
}

fn split_row(line: &str, lineno: usize) -> Result<Vec<String>, ContractError> {
    let inner = line
        .strip_prefix('|')
        .and_then(|l| l.trim_end().strip_suffix('|'))
        .filter(|_| !line.ends_with("\\|"))
        .ok_or_else(|| {
            ContractError::invalid(format!("line {lineno}: table row must end with `|`"))
        })?;
    let mut cells = vec![String::new()];
    let mut chars = inner.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&'|') => {
                chars.next();
                cells.last_mut().expect("cell").push('|');
            }
            '|' => cells.push(String::new()),
            _ => cells.last_mut().expect("cell").push(c),
        }
    }
    Ok(cells.into_iter().map(|c| c.trim().to_string()).collect())
}

// ---------------------------------------------------------------------------------------------
// Rules
// ---------------------------------------------------------------------------------------------

/// The closed set of six rules the evaluator implements. A rule outside the set is refused.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "rule", rename_all = "snake_case")]
pub enum Rule {
    /// `paired_noninferiority(margin=0.05, level=0.90)`
    PairedNoninferiority { margin: f64, level: f64 },
    /// `static_ratio(max=0.90)`
    StaticRatio { max: f64 },
    /// `regression_majority(min=2)`
    RegressionMajority { min: u32 },
    /// `reference_match(source=<sha256>)`
    ReferenceMatch { source: String },
    /// `fields_present(fields=a;b;c)`
    FieldsPresent { fields: Vec<String> },
    /// `human_judgment`
    HumanJudgment,
}

pub const RULE_NAMES: [&str; 6] = [
    "paired_noninferiority",
    "static_ratio",
    "regression_majority",
    "reference_match",
    "fields_present",
    "human_judgment",
];

impl Rule {
    pub fn name(&self) -> &'static str {
        match self {
            Self::PairedNoninferiority { .. } => RULE_NAMES[0],
            Self::StaticRatio { .. } => RULE_NAMES[1],
            Self::RegressionMajority { .. } => RULE_NAMES[2],
            Self::ReferenceMatch { .. } => RULE_NAMES[3],
            Self::FieldsPresent { .. } => RULE_NAMES[4],
            Self::HumanJudgment => RULE_NAMES[5],
        }
    }

    pub fn parse(text: &str) -> Result<Self, ContractError> {
        let text = text.trim();
        let (name, params) = match text.split_once('(') {
            Some((n, rest)) => {
                let body = rest
                    .strip_suffix(')')
                    .ok_or_else(|| ContractError::invalid(format!("rule {text:?}: missing `)`")))?;
                (n.trim(), parse_params(body, text)?)
            }
            None => (text, BTreeMap::new()),
        };
        if !RULE_NAMES.contains(&name) {
            return Err(ContractError::invalid(format!(
                "unknown rule {name:?}: expected one of {}",
                RULE_NAMES.join(", ")
            )));
        }
        let mut p = Params {
            rule: name,
            map: params,
        };
        let rule = match name {
            "paired_noninferiority" => Self::PairedNoninferiority {
                margin: p.unit_float("margin")?,
                level: p.unit_float("level")?,
            },
            "static_ratio" => Self::StaticRatio {
                max: p.unit_float("max")?,
            },
            "regression_majority" => Self::RegressionMajority {
                min: p
                    .take("min")?
                    .parse::<u32>()
                    .ok()
                    .filter(|n| *n >= 1)
                    .ok_or_else(|| {
                        ContractError::invalid(
                            "rule regression_majority: `min` must be an integer >= 1",
                        )
                    })?,
            },
            "reference_match" => {
                let source = p.take("source")?;
                if !is_sha256_hex(&source) {
                    return Err(ContractError::invalid(
                        "rule reference_match: `source` must be a 64-hex-digit sha256",
                    ));
                }
                Self::ReferenceMatch {
                    source: source.to_ascii_lowercase(),
                }
            }
            "fields_present" => {
                let fields: Vec<String> = p
                    .take("fields")?
                    .split(';')
                    .map(|f| f.trim().to_string())
                    .collect();
                if fields.iter().any(String::is_empty) {
                    return Err(ContractError::invalid(
                        "rule fields_present: `fields` is a `;`-separated list of names",
                    ));
                }
                Self::FieldsPresent { fields }
            }
            _ => Self::HumanJudgment,
        };
        p.finish()?;
        Ok(rule)
    }
}

impl fmt::Display for Rule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PairedNoninferiority { margin, level } => {
                write!(f, "paired_noninferiority(margin={margin}, level={level})")
            }
            Self::StaticRatio { max } => write!(f, "static_ratio(max={max})"),
            Self::RegressionMajority { min } => write!(f, "regression_majority(min={min})"),
            Self::ReferenceMatch { source } => write!(f, "reference_match(source={source})"),
            Self::FieldsPresent { fields } => {
                write!(f, "fields_present(fields={})", fields.join(";"))
            }
            Self::HumanJudgment => f.write_str("human_judgment"),
        }
    }
}

fn parse_params(body: &str, whole: &str) -> Result<BTreeMap<String, String>, ContractError> {
    let mut map = BTreeMap::new();
    if body.trim().is_empty() {
        return Ok(map);
    }
    for part in body.split(',') {
        let Some((k, v)) = part.split_once('=') else {
            return Err(ContractError::invalid(format!(
                "rule {whole:?}: parameter {part:?} is not `key=value`"
            )));
        };
        if map
            .insert(k.trim().to_string(), v.trim().to_string())
            .is_some()
        {
            return Err(ContractError::invalid(format!(
                "rule {whole:?}: duplicate parameter {:?}",
                k.trim()
            )));
        }
    }
    Ok(map)
}

struct Params<'a> {
    rule: &'a str,
    map: BTreeMap<String, String>,
}

impl Params<'_> {
    fn take(&mut self, key: &str) -> Result<String, ContractError> {
        self.map.remove(key).ok_or_else(|| {
            ContractError::invalid(format!("rule {}: missing parameter `{key}`", self.rule))
        })
    }
    /// A float strictly between 0 and 1.
    fn unit_float(&mut self, key: &str) -> Result<f64, ContractError> {
        let rule = self.rule;
        self.take(key)?
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite() && *v > 0.0 && *v < 1.0)
            .ok_or_else(|| {
                ContractError::invalid(format!("rule {rule}: `{key}` must be a number in (0, 1)"))
            })
    }
    fn finish(self) -> Result<(), ContractError> {
        match self.map.keys().next() {
            None => Ok(()),
            Some(k) => Err(ContractError::invalid(format!(
                "rule {}: unknown parameter `{k}`",
                self.rule
            ))),
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Manifest and digest
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    /// `(relative path, hex sha256)`, sorted by path.
    pub entries: Vec<(String, String)>,
}

/// Hash every regular file in `dir` except `MANIFEST.sha256`. Refuses symlinks and subdirectories.
pub fn manifest(dir: &Path) -> Result<Manifest, ContractError> {
    let read = fs::read_dir(dir)
        .map_err(|e| ContractError::io(format!("read contract directory {}", dir.display()), e))?;
    let mut entries = Vec::new();
    for entry in read {
        let entry = entry.map_err(|e| ContractError::io("read directory entry", e))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name == MANIFEST_FILE {
            continue;
        }
        let path = entry.path();
        let meta = fs::symlink_metadata(&path)
            .map_err(|e| ContractError::io(format!("stat {}", path.display()), e))?;
        if !meta.file_type().is_file() {
            return Err(ContractError::NotRegular(format!(
                "{name}: contracts hold regular files only (no symlinks or subdirectories)"
            )));
        }
        let bytes = fs::read(&path)
            .map_err(|e| ContractError::io(format!("read {}", path.display()), e))?;
        entries.push((name, hex::encode(Sha256::digest(&bytes))));
    }
    entries.sort();
    Ok(Manifest { entries })
}

impl Manifest {
    /// `<sha256>  <path>` per line, sorted by path, newline-terminated.
    pub fn text(&self) -> String {
        self.entries
            .iter()
            .map(|(p, h)| format!("{h}  {p}\n"))
            .collect()
    }

    /// SHA-256 of [`Manifest::text`], hex.
    pub fn digest(&self) -> String {
        digest_of_manifest_text(&self.text())
    }
}

pub fn digest_of_manifest_text(text: &str) -> String {
    hex::encode(Sha256::digest(text.as_bytes()))
}

/// The binding form recorded in `policy_refs`.
pub fn contract_ref(digest: &str) -> String {
    format!("contract:{digest}")
}

// ---------------------------------------------------------------------------------------------
// Contract
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ContractClaim {
    pub claim_id: String,
    pub statement: String,
    pub mandatory: bool,
    /// A heading for the author; nothing branches on it.
    pub ground: String,
    pub rule: Rule,
    pub evidence: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Contract {
    pub id: String,
    pub scope: Scope,
    pub criteria: Vec<ContractClaim>,
    pub task_rows: usize,
    pub regression_rows: usize,
    /// Regular files in the directory, sorted, excluding `MANIFEST.sha256`.
    pub files: Vec<String>,
}

/// Parse and validate a contract directory (draft or frozen). The id is the directory name.
/// Refuses a missing file, a wrong `type:`, no claims, a duplicate claim id and an unknown rule.
/// It does not enforce [`MIN_TASK_ROWS`]; freeze does (see [`Contract::check_freezable`]).
pub fn load_contract(dir: &Path, scope: Scope) -> Result<Contract, ContractError> {
    let id = dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .ok_or_else(|| ContractError::invalid("contract directory has no name"))?;
    if !valid_name(&id) {
        return Err(ContractError::invalid(format!(
            "contract id {id:?} must be letters, digits, `.`, `_` or `-` and not start with `.`"
        )));
    }
    let man = manifest(dir)?;
    let criteria_file = read_list(dir, CRITERIA_FILE, TYPE_CRITERIA)?;
    let tasks = read_list(dir, TASKS_FILE, TYPE_TASKS)?;
    let regression = read_list(dir, REGRESSION_FILE, TYPE_REGRESSION)?;
    read_list(dir, PREDICTION_FILE, TYPE_PREDICTION)?;

    if criteria_file
        .meta
        .get("contract_version")
        .map(String::as_str)
        != Some(CONTRACT_VERSION)
    {
        return Err(ContractError::invalid(format!(
            "{CRITERIA_FILE}: `contract_version: {CONTRACT_VERSION}` required"
        )));
    }
    for col in [
        "claim_id",
        "statement",
        "mandatory",
        "ground",
        "rule",
        "evidence",
    ] {
        if !criteria_file.headers.iter().any(|h| h == col) {
            return Err(ContractError::invalid(format!(
                "{CRITERIA_FILE}: missing column `{col}`"
            )));
        }
    }
    let mut claims = Vec::new();
    let mut seen = BTreeSet::new();
    for row in &criteria_file.rows {
        let claim_id = row["claim_id"].clone();
        if !valid_name(&claim_id) || !seen.insert(claim_id.clone()) {
            return Err(ContractError::invalid(format!(
                "{CRITERIA_FILE}: claim_id {claim_id:?} is invalid or duplicated"
            )));
        }
        let mandatory = match row["mandatory"].as_str() {
            "yes" => true,
            "no" => false,
            other => {
                return Err(ContractError::invalid(format!(
                    "{CRITERIA_FILE}: claim {claim_id}: mandatory must be yes or no, got {other:?}"
                )))
            }
        };
        let rule = Rule::parse(&row["rule"]).map_err(|e| {
            ContractError::invalid(format!("{CRITERIA_FILE}: claim {claim_id}: {e}"))
        })?;
        claims.push(ContractClaim {
            claim_id,
            statement: row["statement"].clone(),
            mandatory,
            ground: row["ground"].clone(),
            rule,
            evidence: row["evidence"].clone(),
        });
    }
    if claims.is_empty() {
        return Err(ContractError::invalid(format!(
            "{CRITERIA_FILE}: a contract with no claims judges nothing"
        )));
    }
    Ok(Contract {
        id,
        scope,
        criteria: claims,
        task_rows: tasks.rows.len(),
        regression_rows: regression.rows.len(),
        files: man.entries.into_iter().map(|(p, _)| p).collect(),
    })
}

fn read_list(dir: &Path, name: &str, kind: &str) -> Result<ListFile, ContractError> {
    let path = dir.join(name);
    let text = fs::read_to_string(&path)
        .map_err(|e| ContractError::io(format!("read {}", path.display()), e))?;
    let list =
        parse_list_file(&text).map_err(|e| ContractError::invalid(format!("{name}: {e}")))?;
    if list.kind != kind {
        return Err(ContractError::invalid(format!(
            "{name}: type must be {kind}, got {:?}",
            list.kind
        )));
    }
    Ok(list)
}

impl Contract {
    /// Freeze-time rules beyond parsing: enough task rows, and no client scope until contained
    /// client labs exist (DR-2).
    pub fn check_freezable(&self) -> Result<(), ContractError> {
        if let Scope::Client(_) = self.scope {
            return Err(ContractError::invalid(
                "client_scope_unavailable: client scopes need contained client labs (not yet available)",
            ));
        }
        if self.task_rows < MIN_TASK_ROWS {
            return Err(ContractError::invalid(format!(
                "{TASKS_FILE} has {} rows; at least {MIN_TASK_ROWS} are required",
                self.task_rows
            )));
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------------------------
// Frozen-directory verification (unix ownership)
// ---------------------------------------------------------------------------------------------

/// Uid of an account, from `/etc/passwd`.
pub fn lookup_uid(name: &str) -> Option<u32> {
    let passwd = fs::read_to_string("/etc/passwd").ok()?;
    passwd.lines().find_map(|l| {
        let mut f = l.split(':');
        (f.next()? == name).then(|| f.nth(1)?.parse().ok())?
    })
}

/// Account name for a uid, from `/etc/passwd`.
pub fn lookup_user_name(uid: u32) -> Option<String> {
    let passwd = fs::read_to_string("/etc/passwd").ok()?;
    passwd.lines().find_map(|l| {
        let mut f = l.split(':');
        let name = f.next()?;
        (f.nth(1)?.parse::<u32>().ok()? == uid).then(|| name.to_string())
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FileOwner {
    pub path: String,
    pub sha256: String,
    pub uid: Option<u32>,
    pub owner: Option<String>,
    pub mode: Option<String>,
}

/// Per-file hash, owner and mode for a contract directory.
pub fn file_owners(dir: &Path) -> Result<Vec<FileOwner>, ContractError> {
    let mut out = Vec::new();
    for (path, sha256) in manifest(dir)?.entries {
        let (uid, mode) = stat_owner(&dir.join(&path))?;
        out.push(FileOwner {
            path,
            sha256,
            owner: uid.and_then(lookup_user_name),
            uid,
            mode,
        });
    }
    Ok(out)
}

#[cfg(unix)]
fn stat_owner(path: &Path) -> Result<(Option<u32>, Option<String>), ContractError> {
    use std::os::unix::fs::MetadataExt;
    let m = fs::symlink_metadata(path)
        .map_err(|e| ContractError::io(format!("stat {}", path.display()), e))?;
    Ok((Some(m.uid()), Some(format!("{:04o}", m.mode() & 0o7777))))
}

#[cfg(not(unix))]
fn stat_owner(_: &Path) -> Result<(Option<u32>, Option<String>), ContractError> {
    Ok((None, None))
}

/// Verify a frozen contract directory: `MANIFEST.sha256` exists and equals the recomputed manifest,
/// and, when `expected_owner` is given, the directory and every file is owned by that uid and not
/// writable by group or others. Returns the digest on success. Unix only for the ownership check.
pub fn verify_frozen(dir: &Path, expected_owner: Option<u32>) -> Result<String, ContractError> {
    let recomputed = manifest(dir)?.text();
    let path = dir.join(MANIFEST_FILE);
    let meta = fs::symlink_metadata(&path)
        .map_err(|e| ContractError::io(format!("stat {}", path.display()), e))?;
    if !meta.file_type().is_file() {
        return Err(ContractError::NotRegular(format!(
            "{MANIFEST_FILE} is not a regular file"
        )));
    }
    let recorded = fs::read_to_string(&path)
        .map_err(|e| ContractError::io(format!("read {}", path.display()), e))?;
    if recorded != recomputed {
        return Err(ContractError::Mismatch(
            "contract_digest_mismatch: files differ from MANIFEST.sha256".into(),
        ));
    }
    if let Some(uid) = expected_owner {
        check_owned(dir, uid)?;
        check_owned(&path, uid)?;
        for f in file_owners(dir)? {
            check_owned(&dir.join(&f.path), uid)?;
        }
    }
    Ok(digest_of_manifest_text(&recorded))
}

#[cfg(unix)]
fn check_owned(path: &Path, uid: u32) -> Result<(), ContractError> {
    use std::os::unix::fs::MetadataExt;
    let m = fs::symlink_metadata(path)
        .map_err(|e| ContractError::io(format!("stat {}", path.display()), e))?;
    if m.uid() != uid {
        return Err(ContractError::Mismatch(format!(
            "{}: owned by uid {}, expected {uid}",
            path.display(),
            m.uid()
        )));
    }
    if m.mode() & 0o022 != 0 {
        return Err(ContractError::Mismatch(format!(
            "{}: writable by group or others",
            path.display()
        )));
    }
    Ok(())
}

#[cfg(not(unix))]
fn check_owned(_: &Path, _: u32) -> Result<(), ContractError> {
    Err(ContractError::Mismatch(
        "ownership check unsupported on this platform".into(),
    ))
}
