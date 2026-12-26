//! ADR-019: who may decide what an organization's records mean.
//!
//! A binding has effect only while an approval by an authorized person stands
//! in the `event-bindings` ledger. The actor is the one the socket's peer
//! credentials resolved to; the policy surface `event_bindings` of the cell's
//! active policy says what that actor's role may do for which world.
//!
//! The proposed documents are stored as canonical JSON under
//! `<root>/world-event-maps/<world digest>/<proposal digest>/`. The proposal
//! digest covers the world, the map and the binding together. The ledger holds
//! who did what, never the content.
//!
//! [`decide`] checks and appends under one hold of the stream, so of two
//! deciders who saw the same approval in force only one succeeds. [`in_force`]
//! trusts nothing it read earlier: it verifies the ledger and the stored bytes
//! and asks the active policy again.

use super::world_event_map::{parts, Documents, MAPS_DIR, MAX_MAP_BYTES};
use crate::identity::ResolvedActor;
use crate::ServerConfig;
use sea_forge_authority::{
    active_policy::ACTIVE_POLICY, AuthorityPolicyBundle, EventBindingsSurface,
};
use sea_forge_core::{errors::ForgeError, ids, types::ActorRole};
use sea_forge_ledger::{
    types::{canonical_json, hash_canonical},
    LedgerStream,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};

const LEDGER: &str = "event-bindings";
const PROPOSAL: &str = "event_binding_proposal";
const DECISION: &str = "event_binding_decision";
const EVENT_MAP_FILE: &str = "event-map.json";
const BINDING_FILE: &str = "binding.json";
const SOP_WORLD: &str = "godspeed-fde-sop";

/// What a decider does with a proposal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Decision {
    Approve,
    Refuse,
    Withdraw,
}

/// Which gateway spoke for a delegated actor.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Delegate {
    gateway_actor_id: String,
    gateway_principal: String,
}

/// Who acted, as the identity gate established it.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Person {
    actor_id: String,
    role: ActorRole,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    delegated_by: Option<Delegate>,
}

impl Person {
    fn of(actor: &ResolvedActor) -> Self {
        Self {
            actor_id: actor.actor_id().into(),
            role: actor.role().clone(),
            delegated_by: actor.delegation().map(|d| Delegate {
                gateway_actor_id: d.gateway_actor_id().into(),
                gateway_principal: d.gateway_label(),
            }),
        }
    }

    /// Actor ids compare as `case.record.append` compares principals.
    fn is(&self, other: &Person) -> bool {
        self.actor_id.trim().to_lowercase() == other.actor_id.trim().to_lowercase()
    }
}

#[derive(Serialize, Deserialize)]
struct ProposalRecord {
    proposal_digest: String,
    world_ref: String,
    proposer: Person,
}

#[derive(Serialize, Deserialize)]
struct DecisionRecord {
    proposal_digest: String,
    world_ref: String,
    decision: Decision,
    expected_decision: Option<String>,
    reason: String,
    decider: Person,
    sole_operator: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum State {
    Proposed,
    Refused,
    InForce,
    Replaced,
    Withdrawn,
}

#[derive(Serialize)]
struct Act {
    #[serde(flatten)]
    person: Person,
    at: String,
}

#[derive(Serialize)]
struct Proposal {
    proposal_digest: String,
    state: State,
    proposed_by: Vec<Act>,
    decided_by: Option<Act>,
    /// Set on a proposal that was approved while `sole_operator` was on.
    sole_operator: bool,
    /// The last approval was given by someone who had proposed it by then.
    #[serde(skip)]
    own_approval: bool,
    #[serde(skip)]
    approval_entry: String,
}

#[derive(Default, Serialize)]
struct World {
    in_force: Option<String>,
    /// The entry that last changed what is in force. The same content approved
    /// again is another decision.
    last_decision: Option<String>,
    proposals: Vec<Proposal>,
}

impl World {
    fn proposal(&mut self, digest: &str) -> Option<&mut Proposal> {
        self.proposals
            .iter_mut()
            .find(|p| p.proposal_digest == digest)
    }
}

/// What the ledger says, by `world_ref`.
type Book = BTreeMap<String, World>;

fn refusal(class: &'static str, message: impl Into<String>) -> ForgeError {
    ForgeError::Plan {
        class,
        message: message.into(),
    }
}

fn invalid(message: impl Into<String>) -> ForgeError {
    refusal("event_binding_invalid", message)
}

fn denied(message: impl Into<String>) -> ForgeError {
    refusal("event_binding_denied", message)
}

fn conflict(message: impl Into<String>) -> ForgeError {
    refusal("event_binding_conflict", message)
}

/// The book of a stream whose entries the caller has verified.
fn replay(entries: &sea_forge_ledger::Entries) -> Result<Book, ForgeError> {
    let mut book = Book::new();
    for entry in entries.iter() {
        let at = entry.committed_at.clone();
        match entry.record_kind.as_str() {
            PROPOSAL => {
                let record: ProposalRecord = serde_json::from_value(entry.payload.clone())?;
                let world = book.entry(record.world_ref).or_default();
                let act = Act {
                    person: record.proposer,
                    at,
                };
                match world.proposal(&record.proposal_digest) {
                    Some(proposal) => {
                        if proposal.state == State::Refused {
                            proposal.state = State::Proposed;
                            proposal.decided_by = None;
                        }
                        proposal.proposed_by.push(act);
                    }
                    None => world.proposals.push(Proposal {
                        proposal_digest: record.proposal_digest,
                        state: State::Proposed,
                        proposed_by: vec![act],
                        decided_by: None,
                        sole_operator: false,
                        own_approval: false,
                        approval_entry: String::new(),
                    }),
                }
            }
            DECISION => {
                let record: DecisionRecord = serde_json::from_value(entry.payload.clone())?;
                let world = book.entry(record.world_ref).or_default();
                let digest = record.proposal_digest;
                if record.decision == Decision::Approve {
                    if let Some(old) = world.in_force.replace(digest.clone()) {
                        if let Some(old) = world.proposal(&old) {
                            old.state = State::Replaced;
                        }
                    }
                } else if record.decision == Decision::Withdraw {
                    world.in_force = None;
                }
                if record.decision != Decision::Refuse {
                    world.last_decision = Some(entry.entry_ulid.clone());
                }
                let proposal = world.proposal(&digest).ok_or_else(|| {
                    ForgeError::Internal(
                        "ledger_integrity_error: a decision names no proposal".into(),
                    )
                })?;
                if record.decision == Decision::Approve {
                    // Decided now: a later proposal by the approver changes nothing.
                    proposal.own_approval = proposal
                        .proposed_by
                        .iter()
                        .any(|a| a.person.is(&record.decider));
                }
                proposal.state = match record.decision {
                    Decision::Approve => State::InForce,
                    Decision::Refuse => State::Refused,
                    Decision::Withdraw => State::Withdrawn,
                };
                proposal.decided_by = Some(Act {
                    person: record.decider,
                    at,
                });
                if record.decision == Decision::Approve {
                    proposal.sole_operator = record.sole_operator;
                    proposal.approval_entry = entry.entry_ulid.clone();
                }
            }
            _ => {}
        }
    }
    Ok(book)
}

/// The verified book, read without creating anything.
fn read(root: &Path) -> Result<Book, ForgeError> {
    let stream = LedgerStream::open_existing(root, LEDGER, "sea-forge-server")?;
    if !stream.entries_path().exists() {
        return Ok(Book::new());
    }
    let entries = stream.verified_snapshot_locked()?;
    replay(&entries)
}

/// The `event_bindings` surface of the cell's active policy.
fn surface(root: &Path) -> Result<Option<EventBindingsSurface>, ForgeError> {
    Ok(AuthorityPolicyBundle::load(&root.join(ACTIVE_POLICY))?
        .policy_surfaces
        .event_bindings)
}

/// Whether the approval of `proposal` still stands under the active policy, or
/// the plain reason it does not.
fn holds(
    surface: Option<&EventBindingsSurface>,
    proposal: &Proposal,
    name: &str,
) -> Result<(), String> {
    let approver = &proposal
        .decided_by
        .as_ref()
        .ok_or("the approval has no record")?
        .person;
    let digest = &proposal.proposal_digest;
    let Some(surface) = surface.filter(|s| s.permits(&approver.role, name, "approve")) else {
        return Err(format!(
            "approval {digest} no longer stands: the active policy grants the approver's role {} no `approve` for world {name}",
            json!(approver.role).as_str().unwrap_or("?")
        ));
    };
    if proposal.own_approval && !surface.sole_operator {
        return Err(format!(
            "approval {digest} no longer stands: approved by its own proposer, and the active policy no longer has a sole operator"
        ));
    }
    Ok(())
}

/// The documents of the approved `digest`, when its approval still stands.
fn standing(root: &Path, world_ref: &str, proposal: &Proposal) -> Result<(Value, Value), String> {
    let (name, _) = parts(world_ref).ok_or("the world_ref is malformed")?;
    let documents = stored(root, world_ref, &proposal.proposal_digest)?;
    let surface = surface(root).map_err(|e| format!("the active policy cannot be read: {e}"))?;
    holds(surface.as_ref(), proposal, name)?;
    Ok(documents)
}

/// The surface, when it lets `person` do `act` for the world `name`.
fn authorize(
    config: &ServerConfig,
    root: &Path,
    person: &Person,
    name: &str,
    act: &str,
) -> Result<EventBindingsSurface, ForgeError> {
    let granted = |surface: Result<Option<EventBindingsSurface>, ForgeError>| {
        surface
            .map_err(|error| denied(format!("the active policy cannot be read: {error}")))?
            .filter(|s| s.permits(&person.role, name, act))
            .ok_or_else(|| {
                denied(format!(
                    "the active policy grants role {} no `{act}` for world {name}",
                    json!(person.role).as_str().unwrap_or("?")
                ))
            })
    };
    if !root.join(ACTIVE_POLICY).exists() {
        // A request that is refused leaves nothing behind, so the policy the
        // cell would get is asked before it is published.
        granted(
            crate::active_policy::configured(config, root)
                .map(|p| p.policy_surfaces.event_bindings),
        )?;
        crate::active_policy::publish_if_missing(config, root)?;
    }
    granted(surface(root))
}

/// The world that holds the proposal, and what the decision asks a grant for.
fn addressed<'a>(
    book: &'a mut Book,
    proposal_digest: &str,
) -> Result<(&'a String, &'a mut World), ForgeError> {
    book.iter_mut()
        .find(|(_, w)| {
            w.proposals
                .iter()
                .any(|p| p.proposal_digest == proposal_digest)
        })
        .ok_or_else(|| {
            refusal(
                "event_binding_unknown_proposal",
                format!("no proposal {proposal_digest}"),
            )
        })
}

fn digest_of(world_ref: &str, event_map: &Value, binding: &Value) -> Result<String, ForgeError> {
    hash_canonical(&json!({"world_ref": world_ref, "event_map": event_map, "binding": binding}))
}

/// `<root>/world-event-maps/<world digest>/<proposal digest>` and its parents.
fn levels(root: &Path, world_digest: &str, proposal_digest: &str) -> [PathBuf; 3] {
    let maps = root.join(MAPS_DIR);
    let world = maps.join(world_digest);
    let hex = proposal_digest
        .strip_prefix("sha256:")
        .unwrap_or(proposal_digest);
    let proposal = world.join(hex);
    [maps, world, proposal]
}

/// A directory that is no link.
fn plain_dir(path: &Path) -> Result<(), String> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_symlink() => {
            Err(format!("{} is a symlink", path.display()))
        }
        Ok(meta) if !meta.is_dir() => Err(format!("{} is not a directory", path.display())),
        Ok(_) => Ok(()),
        Err(error) => Err(format!("inspect {}: {error}", path.display())),
    }
}

/// Replace `dir/file` with `bytes` in one step.
fn write_atomically(dir: &Path, file: &str, bytes: &[u8]) -> Result<(), ForgeError> {
    let staged = dir.join(format!(".{}.tmp", ids::random_id("binding")?));
    let written = fs::File::create_new(&staged)
        .and_then(|mut f| f.write_all(bytes).and_then(|()| f.sync_all()))
        .and_then(|()| fs::rename(&staged, dir.join(file)));
    if let Err(error) = written {
        let _ = fs::remove_file(&staged);
        return Err(ForgeError::io("store proposed event binding", error));
    }
    Ok(())
}

/// One stored document: a regular file, not a link, at most
/// [`MAX_MAP_BYTES`], holding exactly the canonical bytes of what it says.
fn load(dir: &Path, file: &str) -> Result<Value, String> {
    let path = dir.join(file);
    let meta = fs::symlink_metadata(&path).map_err(|error| match error.kind() {
        ErrorKind::NotFound => format!("the approved {file} is missing"),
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
    serde_json::from_slice::<Value>(&bytes)
        .ok()
        .filter(|value| canonical_json(value).is_ok_and(|canonical| canonical == bytes))
        .ok_or_else(|| format!("{file} is not what was approved: its bytes changed"))
}

/// The two stored documents of a proposal, when they still hash to it.
fn stored(root: &Path, world_ref: &str, digest: &str) -> Result<(Value, Value), String> {
    let (_, world_digest) = parts(world_ref).ok_or("the world_ref is malformed")?;
    let levels = levels(root, world_digest, digest);
    for level in &levels {
        plain_dir(level)?;
    }
    let event_map = load(&levels[2], EVENT_MAP_FILE)?;
    let binding = load(&levels[2], BINDING_FILE)?;
    if digest_of(world_ref, &event_map, &binding).map_err(|e| e.to_string())? != digest {
        return Err("the stored files are not what was approved: their digest changed".into());
    }
    Ok((event_map, binding))
}

/// `event_binding_propose`: check the documents, store them, record who.
pub(crate) fn propose(
    config: &ServerConfig,
    root: &Path,
    actor: &ResolvedActor,
    event_map: &Value,
    binding: &Value,
) -> Result<Value, ForgeError> {
    // What is checked and hashed is what will be read back.
    let canonical = |value: &Value| -> Result<(Vec<u8>, Value), ForgeError> {
        let bytes = canonical_json(value)?;
        if bytes.len() as u64 > MAX_MAP_BYTES {
            return Err(invalid("a proposed document is larger than 1 MiB"));
        }
        let value = serde_json::from_slice(&bytes)?;
        Ok((bytes, value))
    };
    let (map_bytes, event_map) = canonical(event_map)?;
    let (binding_bytes, binding) = canonical(binding)?;
    let documents = Documents::parse(&event_map, &binding).map_err(invalid)?;
    let world_ref = documents.world_ref();
    let (name, world_digest) =
        parts(world_ref).ok_or_else(|| invalid("the world_ref is malformed"))?;
    if name == SOP_WORLD {
        return Err(invalid(format!(
            "the map of {SOP_WORLD} is built in and cannot be overridden"
        )));
    }
    let person = Person::of(actor);
    authorize(config, root, &person, name, "propose")?;
    let digest = digest_of(world_ref, &event_map, &binding)?;

    let stream = LedgerStream::open(root, LEDGER, actor.actor_id())?;
    let _hold = stream.hold()?;
    stream.verify()?;
    let levels = levels(root, world_digest, &digest);
    for level in &levels {
        if let Err(error) = fs::create_dir(level) {
            if error.kind() != ErrorKind::AlreadyExists {
                return Err(ForgeError::io("create event binding directory", error));
            }
        }
        plain_dir(level).map_err(ForgeError::UnsafePath)?;
    }
    write_atomically(&levels[2], EVENT_MAP_FILE, &map_bytes)?;
    write_atomically(&levels[2], BINDING_FILE, &binding_bytes)?;

    let entries = stream.read_entries()?;
    let mut book = replay(&entries)?;
    let known = book
        .entry(world_ref.to_string())
        .or_default()
        .proposal(&digest);
    let owed = known.as_ref().is_none_or(|p| {
        p.state == State::Refused || !p.proposed_by.iter().any(|a| a.person.is(&person))
    });
    let state = match known {
        Some(p) if p.state != State::Refused => p.state,
        _ => State::Proposed,
    };
    if owed {
        stream.commit_typed(
            PROPOSAL,
            vec![digest.clone()],
            &ProposalRecord {
                proposal_digest: digest.clone(),
                world_ref: world_ref.into(),
                proposer: person,
            },
            vec![],
        )?;
    }
    Ok(json!({"ok": true, "proposal_digest": digest, "world_ref": world_ref, "state": state}))
}

/// `event_binding_decide`: approve, refuse or withdraw under one hold.
pub(crate) fn decide(
    config: &ServerConfig,
    root: &Path,
    actor: &ResolvedActor,
    proposal_digest: &str,
    decision: Decision,
    expected_decision: Option<String>,
    reason: &str,
) -> Result<Value, ForgeError> {
    if reason.trim().is_empty() {
        return Err(invalid("a decision needs a reason"));
    }
    let person = Person::of(actor);
    // Refusing takes the same grant as approving.
    let act = match decision {
        Decision::Approve | Decision::Refuse => "approve",
        Decision::Withdraw => "withdraw",
    };
    let may = |world_ref: &str| {
        let (name, _) = parts(world_ref).ok_or_else(|| invalid("the world_ref is malformed"))?;
        authorize(config, root, &person, name, act)
    };
    // Asked first of what is there, so a request without a grant writes nothing.
    may(addressed(&mut read(root)?, proposal_digest)?.0)?;
    let stream = LedgerStream::open(root, LEDGER, actor.actor_id())?;
    let _hold = stream.hold()?;
    stream.verify()?;
    let entries = stream.read_entries()?;
    let mut book = replay(&entries)?;
    let (world_ref, world) = addressed(&mut book, proposal_digest)?;
    let (name, _) = parts(world_ref).ok_or_else(|| invalid("the world_ref is malformed"))?;
    let surface = may(world_ref)?;
    let last_decision = world.last_decision.clone();
    let in_force = world.in_force.clone();
    let proposal = world
        .proposal(proposal_digest)
        .ok_or_else(|| ForgeError::Internal("proposal vanished".into()))?;
    if decision == Decision::Approve {
        if !surface.sole_operator && proposal.proposed_by.iter().any(|a| a.person.is(&person)) {
            return Err(denied("nobody approves their own proposal"));
        }
        stored(root, world_ref, proposal_digest).map_err(invalid)?;
    }
    if expected_decision != last_decision {
        return Err(conflict(format!(
            "you saw {} as the last decision for this world, but it is {}",
            expected_decision.as_deref().unwrap_or("none"),
            last_decision.as_deref().unwrap_or("none"),
        )));
    }
    match (decision, proposal.state) {
        // An approval that no longer stands can be given again.
        (Decision::Approve, State::InForce) if holds(Some(&surface), proposal, name).is_ok() => {
            return Err(conflict("this proposal is already in force"))
        }
        (Decision::Approve, State::Refused) => {
            return Err(conflict("this proposal was refused; propose it again"))
        }
        (Decision::Refuse, state) if state != State::Proposed => {
            return Err(conflict("only an undecided proposal can be refused"))
        }
        (Decision::Withdraw, state) if state != State::InForce => {
            return Err(conflict("only the binding in force can be withdrawn"))
        }
        _ => {}
    }
    let committed = stream.commit_typed(
        DECISION,
        vec![proposal_digest.into()],
        &DecisionRecord {
            proposal_digest: proposal_digest.into(),
            world_ref: world_ref.clone(),
            decision,
            expected_decision,
            reason: reason.into(),
            decider: person,
            sole_operator: surface.sole_operator,
        },
        vec![],
    )?;
    let made = Some(committed.entry_ulid().to_string());
    let (state, now, last) = match decision {
        Decision::Approve => (State::InForce, Some(proposal_digest.to_string()), made),
        Decision::Refuse => (State::Refused, in_force, last_decision),
        Decision::Withdraw => (State::Withdrawn, None, made),
    };
    Ok(
        json!({"ok": true, "proposal_digest": proposal_digest, "world_ref": world_ref,
              "decision": decision, "state": state, "in_force": now, "last_decision": last,
              "sole_operator": surface.sole_operator}),
    )
}

/// `event_binding_list`: who proposed and decided what, per world, and whether
/// the binding in force still stands. No content.
pub(crate) fn list(root: &Path) -> Result<Value, ForgeError> {
    let worlds: Vec<Value> = read(root)?
        .into_iter()
        .map(|(world_ref, world)| {
            let why = world
                .proposals
                .iter()
                .find(|p| Some(&p.proposal_digest) == world.in_force.as_ref())
                .map(|proposal| standing(root, &world_ref, proposal).err());
            json!({"world_ref": world_ref, "in_force": world.in_force,
                   "last_decision": world.last_decision,
                   "stands": matches!(why, Some(None)), "reason": why.flatten(),
                   "proposals": world.proposals})
        })
        .collect();
    Ok(json!({"ok": true, "worlds": worlds}))
}

/// The documents of the binding in force for a world, and what an event that
/// rests on it must say about its approval.
pub(super) struct Approved {
    pub event_map: Value,
    pub binding: Value,
    pub note: String,
}

/// The binding in force for `world_ref`, or the plain reason there is none.
pub(super) fn in_force(root: &Path, world_ref: &str) -> Result<Approved, String> {
    let (_, world_digest) =
        parts(world_ref).ok_or("the world_ref is malformed, so no map applies")?;
    let mut book = read(root).map_err(|e| format!("the event-binding ledger is refused: {e}"))?;
    let Some(world) = book.get_mut(world_ref) else {
        let [maps, dir, _] = levels(root, world_digest, "");
        return Err(
            if [maps, dir].iter().all(|d| fs::symlink_metadata(d).is_ok()) {
                "files are installed for this world, but nobody approved them".into()
            } else {
                "no event binding is approved for this world".into()
            },
        );
    };
    let Some(digest) = world.in_force.clone() else {
        let why = match world.proposals.last().map(|p| p.state) {
            Some(State::Withdrawn) => "the approval was withdrawn",
            Some(State::Refused) => "the proposed binding was refused",
            _ => "a binding is proposed but nobody approved it",
        };
        return Err(format!("no approval stands: {why}"));
    };
    let proposal = world
        .proposal(&digest)
        .ok_or("the approval has no record")?;
    let (event_map, binding) = standing(root, world_ref, proposal)?;
    let sole = if proposal.sole_operator {
        ", a sole-operator approval"
    } else {
        ""
    };
    Ok(Approved {
        event_map,
        binding,
        note: format!(
            "binding approved as {digest} (ledger entry {}){sole}",
            proposal.approval_entry
        ),
    })
}
