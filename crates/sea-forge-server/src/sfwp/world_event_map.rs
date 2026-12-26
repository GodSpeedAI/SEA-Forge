//! Which declared element an interaction record addresses, per organizational
//! world. [`World`] is the only path from a record kind to a `semantic_ref`;
//! when it cannot answer from a declared source it says why, and the caller
//! records an `unmapped` gap. Nothing is invented.
//!
//! Sources, in order:
//! - The built-in map of the `godspeed-fde-sop` world (WP-13
//!   `.sea/interaction/fde-sop/source-translation-map.md`). It needs no
//!   approval and nothing can override it.
//! - The binding in force for one exact world (ADR-019,
//!   [`super::event_bindings`]): an authorized person approved these exact
//!   bytes, and the active policy still lets that person's role approve. Files
//!   alone have no effect.
//!
//! A proposal holds two documents:
//! - the event map, DomainForge's `domainforge-event-map/v1` projection;
//! - the binding, `sea-forge-event-binding/v2`: which operation or concept
//!   each record kind reports.
//!
//! ```json
//! {"schema_version": "sea-forge-event-binding/v2",
//!  "world_ref": "world:<name>@sha256:<64 hex>",
//!  "bindings": {
//!    "episode.frozen": {"operation": "<event-map operation>"},
//!    "decision.no_self_settlement": {"semantic_ref": "<event-map concept>",
//!                                    "operation": "<name>"}}}
//! ```
//!
//! Record kinds are `episode.frozen`, `episode.settled`, `run.started` and
//! `decision.no_self_settlement`; a binding row for any other is refused. A
//! proposal is refused as a whole when the two
//! documents name different worlds, when any map row carries a foreign
//! namespace or a `declaration_key` that does not match its `semantic_ref`, or
//! when any binding row names something the map does not declare.

use super::event_bindings;
use super::interaction_events::declaration_key;
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

/// The directory under the cell root that holds the installed maps.
pub const MAPS_DIR: &str = "world-event-maps";
/// The record kinds an interaction event reports, so the only ones a binding
/// may name.
const RECORD_KINDS: [&str; 4] = [
    "episode.frozen",
    "episode.settled",
    "run.started",
    "decision.no_self_settlement",
];
/// Largest map or binding file that is read.
pub const MAX_MAP_BYTES: u64 = 1024 * 1024;

const SOP_WORLD: &str = "godspeed-fde-sop";
const EVENT_MAP_SCHEMA: &str = "domainforge-event-map/v1";
const BINDING_SCHEMA: &str = "sea-forge-event-binding/v2";

/// What an event about one record kind reports.
pub(super) struct Mapping {
    pub semantic_ref: String,
    pub operation: String,
    /// The envelope's `limitations` entry: where the `semantic_ref` came from.
    pub limitation: String,
    /// From an approved binding, so the built event is checked against the
    /// schema.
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
pub(super) fn parts(world_ref: &str) -> Option<(&str, &str)> {
    let (name, digest) = world_ref.strip_prefix("world:")?.split_once("@sha256:")?;
    let hex = digest.len() == 64
        && digest
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    hex.then_some((name, digest))
}

/// What one read of a world's sources says: the built-in map, the binding in
/// force, or the reason there is none.
pub(super) enum World {
    BuiltIn,
    Approved { documents: Documents, note: String },
    Unmapped(String),
}

impl World {
    pub(super) fn read(root: &Path, world_ref: &str) -> Self {
        if world_ref
            .strip_prefix("world:")
            .and_then(|r| r.split_once('@'))
            .is_some_and(|(name, _)| name == SOP_WORLD)
        {
            return Self::BuiltIn;
        }
        let approved = event_bindings::in_force(root, world_ref).and_then(|approved| {
            Ok(Self::Approved {
                documents: Documents::parse(&approved.event_map, &approved.binding)?,
                note: approved.note,
            })
        });
        approved.unwrap_or_else(Self::Unmapped)
    }

    /// The mapping of record kind `what`, or the plain reason there is none.
    pub(super) fn mapping(&self, world_ref: &str, what: &str) -> Result<Mapping, String> {
        let refused =
            |why: &str| format!("episode pins {world_ref}: {why}; no semantic_ref is invented");
        match self {
            Self::BuiltIn => {
                let (clause, semantic_ref, operation) =
                    built_in(what).ok_or_else(|| format!("no translation-map row for {what}"))?;
                Ok(Mapping {
                    semantic_ref: semantic_ref.into(),
                    operation: operation.into(),
                    limitation: format!("semantic_ref from translation-map row {clause}"),
                    from_file: false,
                })
            }
            Self::Approved { documents, note } => {
                let mut mapping = documents.resolve(what).map_err(|why| refused(&why))?;
                mapping.limitation = format!("{}; {note}", mapping.limitation);
                Ok(mapping)
            }
            Self::Unmapped(why) => Err(refused(why)),
        }
    }
}

/// An event map and its binding that passed every content check.
pub(super) struct Documents {
    map: EventMap,
    binding: BindingFile,
}

impl Documents {
    /// Both documents, or the plain reason the pair is refused. Every binding
    /// row is resolved, so a pair that passes has no row that cannot be.
    pub(super) fn parse(event_map: &Value, binding: &Value) -> Result<Self, String> {
        let documents = Self {
            map: document(event_map, "event map", EVENT_MAP_SCHEMA)?,
            binding: document(binding, "binding", BINDING_SCHEMA)?,
        };
        let (map, binding) = (&documents.map, &documents.binding);
        if map.world_ref != binding.world_ref {
            return Err(format!(
                "the event map names {} and the binding names {}, a stale or foreign world identity",
                map.world_ref, binding.world_ref
            ));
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
        for what in binding.bindings.keys() {
            if !RECORD_KINDS.contains(&what.as_str()) {
                return Err(format!("the binding names an unknown record kind {what}"));
            }
            documents.resolve(what)?;
        }
        Ok(documents)
    }

    pub(super) fn world_ref(&self) -> &str {
        &self.binding.world_ref
    }

    fn resolve(&self, what: &str) -> Result<Mapping, String> {
        let bound = self
            .binding
            .bindings
            .get(what)
            .ok_or_else(|| format!("the binding has no binding for {what}"))?;
        if bound.operation.is_empty() {
            return Err(format!("the binding for {what} has an empty operation"));
        }
        let (semantic_ref, limitation) = match &bound.semantic_ref {
            Some(semantic_ref) => {
                if !self
                    .map
                    .concepts
                    .iter()
                    .any(|c| c.semantic_ref == *semantic_ref)
                {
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
                let mut found = self
                    .map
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
}

fn document<T: DeserializeOwned>(value: &Value, name: &str, schema: &str) -> Result<T, String> {
    if value["schema_version"] != schema {
        return Err(format!("the {name} has an unknown schema_version"));
    }
    T::deserialize(value).map_err(|error| format!("the {name} is not a {schema}: {error}"))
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
