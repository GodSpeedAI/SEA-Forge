//! #111: `CepAuthorityService::preview` is read-only, fail-closed, and agrees with `decide`.

use sea_forge_authority::cep::{CepAuthorityService, PreviewOutcome};
use sea_forge_authority::{AuthorityPolicyBundle, PolicyAuthorityEngine};
use sea_forge_core::types::{Actor, ActorRole};
use sea_forge_domainforge::{SeaSourceSet, SourceFile, WorldRegistry};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

const SRC: &str = "@namespace \"t\"\nentity \"Tank\" { key id: uuid }\n";

fn world_registry() -> (WorldRegistry, String) {
    let mut reg = WorldRegistry::new();
    let set = SeaSourceSet {
        entry_uri: "demo.sea".into(),
        files: vec![SourceFile {
            uri: "demo.sea".into(),
            sha256: hex::encode(Sha256::digest(SRC.as_bytes())),
            content: SRC.into(),
        }],
    };
    let world = reg.register_source_set("demo", &set).unwrap().to_string();
    (reg, world)
}

fn bundle(rules: &str) -> AuthorityPolicyBundle {
    sea_forge_core::yaml::from_str(&format!(
        "version: \"0.1\"\nallow_degraded: true\nrules:\n{rules}"
    ))
    .unwrap()
}

fn rule(name: &str, kind: &str, extra: &str) -> String {
    format!("  - name: {name}\n    verdict: allow\n    actor_role: service\n    operation_kind: {kind}\n{extra}")
}

fn request(world: &str, op: &str, kind: &str, name: &str, resource: &str) -> Value {
    let id = format!("env-authority_request-{op}");
    json!({
        "envelope_id": id,
        "cep_version": "1.0.0", "envelope_version": "1.0", "envelope_kind": "authority_request",
        "created_at": "2026-10-04T12:00:00Z", "created_by": "cognate",
        "scope": {"evaluation_context": "cognate-authority_request", "world_ref": world},
        "boundary_record": {
            "scope": "authority request for one Cognate operation",
            "included_sections": ["authority", "references", "states", "transformations"],
            "excluded_sections": [], "known_omissions": ["payload content is not carried"],
            "unknowns": [], "redactions": [], "compression_notes": [],
            "out_of_scope_entities": [], "classification": "internal", "limitations": []
        },
        "completeness_status": "partial", "omission_status": "marked",
        "provenance_refs": [format!("prov-{op}")],
        "validation_status": "valid", "lineage_refs": [],
        "provenance": [{
            "provenance_id": format!("prov-{op}"), "source_system_refs": ["cognate"],
            "producer_refs": ["cognate"], "production_method": "governed_operation",
            "created_at": "2026-10-04T12:00:00Z"
        }],
        "authority": [{"authority_id": "auth-1", "subject_actor_ref": "actor:alice"}],
        "transformations": [{"transformation_id": "tr-1", "transformation_type": "capability_invocation"}],
        "references": [{
            "ref_id": "ref-resource-1", "ref_type": "artifact_id", "target_uri_or_id": resource,
            "availability_status": "available", "integrity_status": "verifiable"
        }],
        "states": [{"state_id": "st-1", "state_type": "declared_state", "subject_ref": "run:1"}],
        "extensions": {
            "cep.profile": {"profile_id": "godspeed.authority_request", "profile_version": "1.0.0"},
            "godspeed.authority_request": {
                "operation_id": op, "correlation_id": "corr-1",
                "operation_kind": kind, "operation_name": name, "resource_id": resource
            }
        }
    })
}

fn caller() -> Actor {
    Actor {
        actor_id: "cognate-service".into(),
        role: ActorRole::Service,
    }
}

struct Fixture {
    root: tempfile::TempDir,
    bundle: AuthorityPolicyBundle,
    engine: PolicyAuthorityEngine,
    worlds: WorldRegistry,
    world: String,
}

fn fixture(rules: &str) -> Fixture {
    let (worlds, world) = world_registry();
    let bundle = bundle(rules);
    let engine = PolicyAuthorityEngine::new(bundle.clone()).unwrap();
    Fixture {
        root: tempfile::tempdir().unwrap(),
        bundle,
        engine,
        worlds,
        world,
    }
}

impl Fixture {
    fn service(&self) -> CepAuthorityService<'_> {
        CepAuthorityService {
            engine: &self.engine,
            bundle: &self.bundle,
            worlds: &self.worlds,
            root: self.root.path(),
            approval_ttl: time::Duration::hours(24),
            criteria: Default::default(),
        }
    }
}

fn walk(dir: &std::path::Path) -> Vec<String> {
    let mut out = vec![];
    if let Ok(entries) = std::fs::read_dir(dir) {
        for e in entries.flatten() {
            out.push(e.path().to_string_lossy().into_owned());
            if e.path().is_dir() {
                out.extend(walk(&e.path()));
            }
        }
    }
    out
}

/// Every path under `dir` with the bytes of every file: any create, delete or write changes it.
fn snapshot(dir: &std::path::Path) -> Vec<(String, Option<Vec<u8>>)> {
    let mut all: Vec<(String, Option<Vec<u8>>)> = walk(dir)
        .into_iter()
        .map(|p| {
            let bytes = std::fs::read(&p).ok();
            (p, bytes)
        })
        .collect();
    all.sort();
    all
}

fn decision_of(d: &sea_forge_authority::cep::CepDecision) -> String {
    d.envelope["extensions"]["godspeed.authority_decision"]["decision"]
        .as_str()
        .unwrap()
        .to_string()
}

fn rules() -> String {
    format!(
        "{}{}",
        rule("allow-actions", "cognate_action", ""),
        rule(
            "gate-capabilities",
            "cognate_capability",
            "    requires_approval: true\n"
        )
    )
}

#[test]
fn preview_on_an_empty_root_creates_nothing() {
    let f = fixture(&rules());
    let before = snapshot(f.root.path());
    let req = request(&f.world, "op-1", "action", "run.start", "agent.echo");
    let p = f.service().preview(&req, &caller());
    assert_eq!(p.outcome, PreviewOutcome::WouldAllow, "{p:?}");
    assert_eq!(snapshot(f.root.path()), before);
    assert!(!f.root.path().join("ledgers").exists());
}

#[test]
fn preview_leaves_an_existing_ledger_byte_identical() {
    let f = fixture(&rules());
    // Seed a ledger with one real decision, then preview other operations.
    f.service()
        .decide(
            &request(&f.world, "op-seed", "action", "run.start", "a"),
            &caller(),
        )
        .unwrap();
    let before = snapshot(f.root.path());
    for (op, kind, name) in [
        ("op-a", "action", "run.start"),
        ("op-c", "capability", "tool.ping"),
        ("op-seed", "action", "run.start"),
    ] {
        f.service()
            .preview(&request(&f.world, op, kind, name, name), &caller());
        assert_eq!(snapshot(f.root.path()), before, "{op}");
    }
}

#[test]
fn preview_matches_the_following_decision() {
    // allow, approval required, and deny (no rule for the surface).
    for (rules, kind, name, want, outcome) in [
        (
            rules(),
            "action",
            "run.start",
            "allow",
            PreviewOutcome::WouldAllow,
        ),
        (
            rules(),
            "capability",
            "tool.ping",
            "escalate",
            PreviewOutcome::RequiresApproval,
        ),
        (
            rule("allow-actions", "cognate_action", ""),
            "capability",
            "tool.ping",
            "deny",
            PreviewOutcome::WouldDeny,
        ),
    ] {
        let f = fixture(&rules);
        let req = request(&f.world, "op-p", kind, name, name);
        let preview = f.service().preview(&req, &caller());
        assert_eq!(preview.outcome, outcome, "{kind}: {preview:?}");
        let real = f.service().decide(&req, &caller()).unwrap();
        assert_eq!(decision_of(&real), want);
        // After the decision is recorded, a preview still agrees (it reports the recorded decision).
        assert_eq!(f.service().preview(&req, &caller()).outcome, outcome);
    }
}

#[test]
fn preview_is_never_would_allow_when_it_cannot_be_computed() {
    let f = fixture(&rules());
    let ghost = format!("world:demo@sha256:{}", "d".repeat(64));
    let unknown_world = request(&ghost, "op-g", "action", "run.start", "a");
    let mut malformed = request(&f.world, "op-m", "action", "run.start", "a");
    malformed["extensions"]["godspeed.authority_request"]["operation_kind"] = json!("bogus");
    let not_an_envelope = json!({"hello": "world"});
    let mut with_approval = request(&f.world, "op-ap", "action", "run.start", "a");
    with_approval["extensions"]["godspeed.authority_request"]["approval_id"] = json!("apr-op-x");
    let before = snapshot(f.root.path());
    for bad in [unknown_world, malformed, not_an_envelope, with_approval] {
        let p = f.service().preview(&bad, &caller());
        assert_eq!(p.outcome, PreviewOutcome::Indeterminate, "{bad} -> {p:?}");
        assert!(!p.reasons.is_empty());
    }
    assert_eq!(snapshot(f.root.path()), before);
}

#[test]
fn a_preview_conflicting_with_a_recorded_decision_is_indeterminate() {
    let f = fixture(&rules());
    f.service()
        .decide(
            &request(&f.world, "op-1", "action", "run.start", "a"),
            &caller(),
        )
        .unwrap();
    // Same operation id, different request: decide refuses; preview must not say allow.
    let other = request(&f.world, "op-1", "action", "run.stop", "a");
    assert_eq!(
        f.service().preview(&other, &caller()).outcome,
        PreviewOutcome::Indeterminate
    );
}

#[test]
fn a_preview_does_not_change_what_decide_does_next() {
    // decide after N previews is identical to decide with none (no engine or ledger state leaks).
    let a = fixture(&rules());
    let b = fixture(&rules());
    let req_a = request(&a.world, "op-1", "capability", "tool.ping", "tool.ping");
    let req_b = request(&b.world, "op-1", "capability", "tool.ping", "tool.ping");
    for _ in 0..3 {
        a.service().preview(&req_a, &caller());
    }
    let da = a.service().decide(&req_a, &caller()).unwrap();
    let db = b.service().decide(&req_b, &caller()).unwrap();
    assert_eq!(decision_of(&da), decision_of(&db));
    assert_eq!(da.decision.reason_codes, db.decision.reason_codes);
}

// ---- hardening pass 1 (#111) ----

#[test]
fn preview_with_lineage_on_an_empty_root_creates_nothing() {
    // H1: lineage validation used the directory-creating ledger open.
    let f = fixture(&rules());
    let mut req = request(&f.world, "op-l", "action", "run.start", "a");
    req["lineage_refs"] = json!(["env-authority_request-op-other"]);
    let before = snapshot(f.root.path());
    let p = f.service().preview(&req, &caller());
    assert_eq!(p.outcome, PreviewOutcome::WouldAllow, "{p:?}");
    assert_eq!(snapshot(f.root.path()), before);
    assert!(!f.root.path().join("ledgers").exists());
    // And an approval-bearing (rejected) request with lineage also creates nothing.
    let mut ap = req.clone();
    ap["extensions"]["godspeed.authority_request"]["approval_id"] = json!("apr-op-x");
    assert_eq!(
        f.service().preview(&ap, &caller()).outcome,
        PreviewOutcome::Indeterminate
    );
    assert_eq!(snapshot(f.root.path()), before);
}

#[test]
fn malformed_lineage_is_never_previewed_as_allow_and_decide_refuses_it() {
    // H5: a non-array container or a non-string member was silently dropped.
    let f = fixture(&rules());
    for bad in [json!("not-an-array"), json!([1]), json!(["ok", null])] {
        let mut req = request(&f.world, "op-ml", "action", "run.start", "a");
        req["lineage_refs"] = bad.clone();
        let p = f.service().preview(&req, &caller());
        assert_eq!(p.outcome, PreviewOutcome::Indeterminate, "{bad}: {p:?}");
        assert!(f.service().decide(&req, &caller()).is_err(), "{bad}");
    }
}

#[test]
fn a_recorded_decision_is_not_previewed_for_a_different_actor() {
    // H2: the replayed outcome belongs to the actor that asked.
    let f = fixture(&rules());
    let req = request(&f.world, "op-a", "action", "run.start", "a");
    f.service().decide(&req, &caller()).unwrap();
    assert_eq!(
        f.service().preview(&req, &caller()).outcome,
        PreviewOutcome::WouldAllow
    );
    let other = Actor {
        actor_id: "someone-else".into(),
        role: ActorRole::Service,
    };
    let p = f.service().preview(&req, &other);
    assert_eq!(p.outcome, PreviewOutcome::Indeterminate, "{p:?}");
}

#[test]
fn a_tampered_ledger_never_previews_an_allow() {
    // H4: history that fails its hash chain cannot establish an outcome.
    let f = fixture(&rules());
    let req = request(&f.world, "op-t", "action", "run.start", "a");
    f.service().decide(&req, &caller()).unwrap();
    let entries = f.root.path().join("ledgers").join("cognate-authority");
    let path = walk(&entries)
        .into_iter()
        .find(|p| p.ends_with("entries.jsonl"))
        .expect("entries file");
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("run.start"));
    std::fs::write(&path, text.replacen("run.start", "run.stArt", 1)).unwrap();
    let p = f.service().preview(&req, &caller());
    assert_eq!(p.outcome, PreviewOutcome::Indeterminate, "{p:?}");
}

#[cfg(unix)]
#[test]
fn an_unreadable_ledger_never_previews_an_allow() {
    // H3: an inaccessible stream must not read as "no history".
    use std::os::unix::fs::PermissionsExt;
    let f = fixture(&rules());
    let req = request(&f.world, "op-u", "action", "run.start", "a");
    f.service().decide(&req, &caller()).unwrap();
    let dir = f.root.path().join("ledgers").join("cognate-authority");
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o000)).unwrap();
    let other = request(&f.world, "op-u2", "action", "run.start", "a");
    let p = f.service().preview(&other, &caller());
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(p.outcome, PreviewOutcome::Indeterminate, "{p:?}");
}

#[test]
fn previews_leave_the_live_engines_issued_decisions_untouched() {
    // M4: observable state, not just the next verdict.
    let f = fixture(&rules());
    let before = f.engine.issued_decision_count();
    for _ in 0..3 {
        f.service().preview(
            &request(&f.world, "op-i", "action", "run.start", "a"),
            &caller(),
        );
    }
    assert_eq!(f.engine.issued_decision_count(), before);
    f.service()
        .decide(
            &request(&f.world, "op-i", "action", "run.start", "a"),
            &caller(),
        )
        .unwrap();
}

#[test]
fn a_decision_the_commit_would_refuse_is_never_previewed_as_allow() {
    // M1: the commit redaction-checks the serialized decision (it carries the claims), not only the envelope.
    let f = fixture(&rules());
    let mut req = request(&f.world, "op-rd", "action", "run.start", "a");
    req["extensions"]["godspeed.authority_request"]["claims"] =
        json!({"note": "the password is hunter2"});
    let before = snapshot(f.root.path());
    let p = f.service().preview(&req, &caller());
    assert_eq!(p.outcome, PreviewOutcome::Indeterminate, "{p:?}");
    assert!(f.service().decide(&req, &caller()).is_err());
    assert_eq!(
        snapshot(f.root.path())
            .iter()
            .filter(|(p, _)| p.ends_with("entries.jsonl"))
            .count(),
        0,
        "no entry appended by the refused decide; before had {}",
        before.len()
    );
}

// ---- hardening pass 2 (#111) ----

#[test]
fn a_constrained_allow_is_not_previewed_as_would_allow() {
    // A boundary disposition is an allow with constraints a preview cannot show: indeterminate.
    let f = fixture(&rule(
        "bounded",
        "cognate_action",
        "    disposition: boundary\n    boundary_constraints:\n      timeout_secs: [\"30\"]\n",
    ));
    let req = request(&f.world, "op-b", "action", "run.start", "a");
    let p = f.service().preview(&req, &caller());
    assert_eq!(p.outcome, PreviewOutcome::Indeterminate, "{p:?}");
    let real = f.service().decide(&req, &caller()).unwrap();
    assert_eq!(decision_of(&real), "boundary");
}

#[test]
fn a_recorded_allow_is_not_replayed_once_a_fresh_evaluation_would_refuse() {
    // Same actor id, weaker role: the recorded allow must not be reported.
    let f = fixture(&rules());
    let req = request(&f.world, "op-r", "action", "run.start", "a");
    f.service().decide(&req, &caller()).unwrap();
    let weaker = Actor {
        actor_id: caller().actor_id,
        role: ActorRole::Operator,
    };
    let p = f.service().preview(&req, &weaker);
    assert_ne!(p.outcome, PreviewOutcome::WouldAllow, "{p:?}");
    assert_eq!(p.outcome, PreviewOutcome::Indeterminate, "{p:?}");
}

#[test]
fn a_stream_whose_entries_vanished_is_not_pristine_history() {
    let f = fixture(&rules());
    let req = request(&f.world, "op-v", "action", "run.start", "a");
    f.service().decide(&req, &caller()).unwrap();
    let dir = f.root.path().join("ledgers").join("cognate-authority");
    std::fs::remove_file(dir.join("entries.jsonl")).unwrap();
    let p = f.service().preview(
        &request(&f.world, "op-v2", "action", "run.start", "a"),
        &caller(),
    );
    assert_eq!(p.outcome, PreviewOutcome::Indeterminate, "{p:?}");
}

#[test]
fn null_or_empty_lineage_members_are_refused() {
    let f = fixture(&rules());
    for bad in [json!(null), json!([""]), json!(["a\nb"])] {
        let mut req = request(&f.world, "op-nl", "action", "run.start", "a");
        req["lineage_refs"] = bad.clone();
        let p = f.service().preview(&req, &caller());
        assert_eq!(p.outcome, PreviewOutcome::Indeterminate, "{bad}: {p:?}");
    }
}

// ---- hardening pass 3 (#111) ----

#[test]
fn a_hold_stream_that_is_really_another_ledger_never_reads_as_no_holds() {
    // A valid chain copied from the decision ledger into the holds stream must not read as "no holds".
    let f = fixture(&rules());
    f.service()
        .decide(
            &request(&f.world, "op-seed", "action", "run.start", "a"),
            &caller(),
        )
        .unwrap();
    let ledgers = f.root.path().join("ledgers");
    let from = ledgers.join("cognate-authority");
    let to = ledgers.join(sea_forge_authority::decision_holds::STREAM);
    std::fs::create_dir_all(&to).unwrap();
    for name in ["entries.jsonl", "mmr.json", "stream.lock"] {
        if from.join(name).exists() {
            std::fs::copy(from.join(name), to.join(name)).unwrap();
        }
    }
    assert!(
        sea_forge_authority::decision_holds::active_read_only(f.root.path()).is_err(),
        "another ledger's chain read as an empty hold set"
    );
}

#[test]
fn a_damaged_holds_stream_makes_every_preview_indeterminate() {
    // Not only improvement operations: a plain action must not read as allow past damaged hold history.
    let f = fixture(&rules());
    let dir = f
        .root
        .path()
        .join("ledgers")
        .join(sea_forge_authority::decision_holds::STREAM);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("entries.jsonl"), "not a ledger\n").unwrap();
    let p = f.service().preview(
        &request(&f.world, "op-h", "action", "run.start", "a"),
        &caller(),
    );
    assert_eq!(p.outcome, PreviewOutcome::Indeterminate, "{p:?}");
}
