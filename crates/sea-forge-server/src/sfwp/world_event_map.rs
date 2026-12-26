//! Which declared element an interaction record addresses, per organizational
//! world. [`lookup`] is the only path from a record kind to a `semantic_ref`;
//! when it cannot answer from a declared source it says why, and the caller
//! records an `unmapped` gap. Nothing is invented.
//!
//! Sources, in order:
//! - The built-in map of the `godspeed-fde-sop` world (WP-13
//!   `.sea/interaction/fde-sop/source-translation-map.md`). No file can
//!   override it.
//! - Operator-installed files for one exact world, under
//!   `<cell root>/world-event-maps/<64-hex digest of the world_ref>/`:
//!   - `event-map.json`, DomainForge's `domainforge-event-map/v1` projection;
//!   - `binding.json`, `sea-forge-event-binding/v1`: which operation or concept
//!     each record kind reports, and who approved that.
//!
//! ```json
//! {"schema_version": "sea-forge-event-binding/v1",
//!  "world_ref": "world:<name>@sha256:<64 hex>",
//!  "approved_by": "human:operator", "approved_at": "2026-12-26T09:00:00Z",
//!  "bindings": {
//!    "episode.frozen": {"operation": "<event-map operation>"},
//!    "decision.no_self_settlement": {"semantic_ref": "<event-map concept>",
//!                                    "operation": "<name>"}}}
//! ```
//!
//! Record kinds are `episode.frozen`, `episode.settled`, `run.started` and
//! `decision.no_self_settlement`. A file map is refused as a whole when either
//! file names another `world_ref`, or any of its rows carries a foreign
//! namespace or a `declaration_key` that does not match its `semantic_ref`.
//! The files are trusted as far as write access to the cell root is:
//! `approved_by` is recorded, not authenticated.

use super::interaction_events::declaration_key;
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::Path;

/// The directory under the cell root that holds the installed maps.
pub const MAPS_DIR: &str = "world-event-maps";
/// Largest map or binding file that is read.
pub const MAX_MAP_BYTES: u64 = 1024 * 1024;

const SOP_WORLD: &str = "godspeed-fde-sop";
const EVENT_MAP_SCHEMA: &str = "domainforge-event-map/v1";
const BINDING_SCHEMA: &str = "sea-forge-event-binding/v1";

/// What an event about one record kind reports.
pub(super) struct Mapping {
    pub semantic_ref: String,
    pub operation: String,
    /// The envelope's `limitations` entry: where the `semantic_ref` came from.
    pub limitation: String,
    /// From operator files, so the built event is checked against the schema.
    pub from_file: bool,
}

/// One built-in row: the SOP clause, the declared concept it resolves to, and
/// the operation name the event reports.
///
/// Only concepts declared in the world are addressable: `Episode` (rows 2.1b,
/// 7.2d), `evidence::Settlement` (row 7.5a), policy `no_self_settlement` (row
/// 3.2b). The operations `nav_aim` and `nav_claim` are application-contract
/// elements, not concepts, so they are reported in `operation`, not in
/// `semantic_ref`. A run is an execution of the episode (WP-21a): reported
/// against the Episode like its freeze.
fn built_in(what: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match what {
        "episode.frozen" | "run.started" => Some(("7.2d", "godspeed-fde-sop::Episode", "nav_aim")),
        "episode.settled" => Some(("7.5a", "godspeed-fde-sop.evidence::Settlement", "nav_claim")),
        "decision.no_self_settlement" => {
            Some(("3.2b", "godspeed-fde-sop::no_self_settlement", "nav_claim"))
        }
        _ => None,
    }
}

#[derive(Deserialize)]
struct EventMap {
    namespace: String,
    world_ref: String,
    operations: Vec<OperationRow>,
    concepts: Vec<ConceptRow>,
}

#[derive(Deserialize)]
struct OperationRow {
    operation: String,
    semantic_ref: String,
    declaration_key: String,
    #[serde(default)]
    source: Vec<String>,
}

#[derive(Deserialize)]
struct ConceptRow {
    semantic_ref: String,
    declaration_key: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BindingFile {
    #[serde(rename = "schema_version")]
    _schema_version: String,
    world_ref: String,
    approved_by: String,
    approved_at: String,
    bindings: BTreeMap<String, Binding>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Binding {
    operation: String,
    semantic_ref: Option<String>,
}

/// `(name, digest)` of a `world:<name>@sha256:<64 lowercase hex>` reference.
/// The digest becomes a directory name, so nothing else is accepted.
fn parts(world_ref: &str) -> Option<(&str, &str)> {
    let (name, digest) = world_ref.strip_prefix("world:")?.split_once("@sha256:")?;
    let hex = digest.len() == 64
        && digest
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    hex.then_some((name, digest))
}

/// The mapping of record kind `what` in the world `world_ref`, or the plain
/// reason there is none.
pub(super) fn lookup(root: &Path, world_ref: &str, what: &str) -> Result<Mapping, String> {
    if world_ref
        .strip_prefix("world:")
        .and_then(|r| r.split_once('@'))
        .is_some_and(|(name, _)| name == SOP_WORLD)
    {
        let (clause, semantic_ref, operation) =
            built_in(what).ok_or_else(|| format!("no translation-map row for {what}"))?;
        return Ok(Mapping {
            semantic_ref: semantic_ref.into(),
            operation: operation.into(),
            limitation: format!("semantic_ref from translation-map row {clause}"),
            from_file: false,
        });
    }
    installed(root, world_ref, what)
        .map_err(|why| format!("episode pins {world_ref}: {why}; no semantic_ref is invented"))
}

fn installed(root: &Path, world_ref: &str, what: &str) -> Result<Mapping, String> {
    let (_, digest) = parts(world_ref).ok_or("the world_ref is malformed, so no map applies")?;
    let maps = root.join(MAPS_DIR);
    let dir = maps.join(digest);
    for path in [&maps, &dir] {
        match fs::symlink_metadata(path) {
            Ok(meta) if meta.file_type().is_symlink() => {
                return Err(format!("{} is a symlink", path.display()));
            }
            Ok(meta) if !meta.is_dir() => {
                return Err(format!("{} is not a directory", path.display()));
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Err("no event map is installed for this world".into());
            }
            Err(error) => return Err(format!("inspect {}: {error}", path.display())),
        }
    }
    let map: EventMap = load(&dir, "event-map.json", EVENT_MAP_SCHEMA)?;
    let binding: BindingFile = load(&dir, "binding.json", BINDING_SCHEMA)?;
    if map.world_ref != world_ref {
        return Err(format!(
            "event-map.json names {}, a stale or foreign world identity",
            map.world_ref
        ));
    }
    if binding.world_ref != world_ref {
        return Err(format!(
            "binding.json names {}, a stale or foreign world identity",
            binding.world_ref
        ));
    }
    if binding.approved_by.trim().is_empty() {
        return Err("binding.json has an empty approved_by".into());
    }
    if sea_forge_core::timefmt::parse_rfc3339(&binding.approved_at).is_err() {
        return Err("binding.json approved_at is not an RFC3339 time".into());
    }
    let rows = map
        .operations
        .iter()
        .map(|r| (&r.semantic_ref, &r.declaration_key));
    let concepts = map
        .concepts
        .iter()
        .map(|r| (&r.semantic_ref, &r.declaration_key));
    for (semantic_ref, key) in rows.chain(concepts) {
        check_row(&map.namespace, semantic_ref, key)?;
    }
    let bound = binding
        .bindings
        .get(what)
        .ok_or_else(|| format!("binding.json has no binding for {what}"))?;
    if bound.operation.is_empty() {
        return Err(format!("the binding for {what} has an empty operation"));
    }
    let (semantic_ref, limitation) = match &bound.semantic_ref {
        Some(semantic_ref) => {
            if !map.concepts.iter().any(|c| c.semantic_ref == *semantic_ref) {
                return Err(format!(
                    "semantic_ref {semantic_ref} is not declared in the event map"
                ));
            }
            (
                semantic_ref.clone(),
                format!("semantic_ref {semantic_ref} from an event-map concept; the map names no source clause for it"),
            )
        }
        None => {
            let mut found = map
                .operations
                .iter()
                .filter(|r| r.operation == bound.operation);
            let row = found.next().ok_or_else(|| {
                format!(
                    "operation {} is not declared in the event map",
                    bound.operation
                )
            })?;
            if found.any(|other| other.semantic_ref != row.semantic_ref) {
                return Err(format!(
                    "operation {} is declared for more than one semantic_ref",
                    bound.operation
                ));
            }
            let source = if row.source.is_empty() {
                "the row names no source clause".to_string()
            } else {
                format!("source clauses {}", row.source.join(", "))
            };
            (
                row.semantic_ref.clone(),
                format!(
                    "semantic_ref from event-map operation {}; {source}",
                    row.operation
                ),
            )
        }
    };
    Ok(Mapping {
        semantic_ref,
        operation: bound.operation.clone(),
        limitation,
        from_file: true,
    })
}

/// `semantic_ref` is `<namespace>::name` or `<namespace>.<module>::name`, and
/// the row's key is the one that reference yields.
fn check_row(namespace: &str, semantic_ref: &str, key: &str) -> Result<(), String> {
    let own = semantic_ref.split_once("::").is_some_and(|(ns, name)| {
        !namespace.is_empty()
            && !name.is_empty()
            && ns.strip_prefix(namespace).is_some_and(|rest| {
                rest.is_empty() || rest.strip_prefix('.').is_some_and(|m| !m.is_empty())
            })
    });
    if !own {
        return Err(format!(
            "semantic_ref {semantic_ref} is outside the event map's namespace {namespace}"
        ));
    }
    if key != declaration_key(semantic_ref) {
        return Err(format!(
            "declaration_key of {semantic_ref} does not match the one recomputed from it"
        ));
    }
    Ok(())
}

/// Read one installed file: a regular file, not a link, at most
/// [`MAX_MAP_BYTES`], of the expected schema version.
fn load<T: DeserializeOwned>(dir: &Path, file: &str, schema: &str) -> Result<T, String> {
    let path = dir.join(file);
    let meta = fs::symlink_metadata(&path).map_err(|error| match error.kind() {
        std::io::ErrorKind::NotFound => format!("no event map for this world: {file} is missing"),
        _ => format!("inspect {file}: {error}"),
    })?;
    if meta.file_type().is_symlink() {
        return Err(format!("{file} is a symlink"));
    }
    if !meta.is_file() {
        return Err(format!("{file} is not a regular file"));
    }
    let mut bytes = Vec::new();
    fs::File::open(&path)
        .and_then(|f| f.take(MAX_MAP_BYTES + 1).read_to_end(&mut bytes))
        .map_err(|error| format!("read {file}: {error}"))?;
    if bytes.len() as u64 > MAX_MAP_BYTES {
        return Err(format!("{file} is larger than 1 MiB"));
    }
    let value: Value =
        serde_json::from_slice(&bytes).map_err(|error| format!("{file} is not JSON: {error}"))?;
    if value["schema_version"] != schema {
        return Err(format!("{file} has an unknown schema_version"));
    }
    serde_json::from_value(value).map_err(|error| format!("{file} is not a {schema}: {error}"))
}
