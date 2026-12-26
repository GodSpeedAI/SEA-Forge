//! Asks the policy file again whether what it once allowed is still allowed.

use crate::{AuthorityEvaluation, AuthorityPolicyBundle, OpaCandidate, PolicyAuthorityEngine};
use sea_forge_core::{standing::Standing, types::*};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

/// The policy in the file now. One that cannot be read is looked at once more: an
/// editor may be in the middle of saving it.
fn load(path: &Path) -> Option<AuthorityPolicyBundle> {
    AuthorityPolicyBundle::load(path)
        .or_else(|_| {
            std::thread::sleep(Duration::from_millis(150));
            AuthorityPolicyBundle::load(path)
        })
        .ok()
}

/// What a decision was asked about, kept so that it can be asked again.
#[derive(Clone)]
pub(crate) struct Asked {
    actor: Actor,
    run_id: String,
    case_id: String,
    plan_item_id: String,
    sequence: usize,
    action: AuthorityAction,
    workspace_root: PathBuf,
    evidence_refs: Vec<String>,
    artifacts_root: Option<PathBuf>,
    timeout_secs: Option<u64>,
    env_keys: BTreeSet<String>,
    opa_candidate: Option<OpaCandidate>,
    environment: Option<(String, Vec<String>)>,
}

impl Asked {
    pub(crate) fn of(input: &AuthorityEvaluation<'_>) -> Self {
        Self {
            actor: input.actor.clone(),
            run_id: input.run_id.into(),
            case_id: input.case_id.into(),
            plan_item_id: input.plan_item_id.into(),
            sequence: input.sequence,
            action: input.action.clone(),
            workspace_root: input.workspace_root.into(),
            evidence_refs: input.evidence_refs.clone(),
            artifacts_root: input.artifacts_root.map(Path::to_path_buf),
            timeout_secs: input.timeout_secs,
            env_keys: input.env_keys.clone(),
            opa_candidate: input.opa_candidate.cloned(),
            environment: input
                .environment
                .map(|(name, commands)| (name.into(), commands.to_vec())),
        }
    }

    /// The answer of the policy that is in the file now. The identity is
    /// resolved by that policy too, so a principal it no longer knows is
    /// refused.
    fn again(&self, path: &Path) -> Option<Terms> {
        let bundle = load(path)?;
        let binding = bundle.resolve_identity(&self.actor.actor_id, self.actor.role.clone());
        let engine = PolicyAuthorityEngine::new(bundle).ok()?;
        let decision = engine
            .evaluate(AuthorityEvaluation {
                actor: &self.actor,
                binding,
                run_id: &self.run_id,
                case_id: &self.case_id,
                plan_item_id: &self.plan_item_id,
                sequence: self.sequence,
                action: &self.action,
                workspace_root: &self.workspace_root,
                evidence_refs: self.evidence_refs.clone(),
                artifacts_root: self.artifacts_root.as_deref(),
                timeout_secs: self.timeout_secs,
                env_keys: self.env_keys.clone(),
                opa_candidate: self.opa_candidate.as_ref(),
                environment: self
                    .environment
                    .as_ref()
                    .map(|(name, commands)| (name.as_str(), commands.as_slice())),
            })
            .ok()?;
        Some(Terms::of(&engine.bundle, &decision))
    }
}

/// What a decision grants: the verdict and everything the effect is held to.
struct Terms {
    verdict: Verdict,
    sandbox_class: String,
    memory_scope: Option<String>,
    boundaries: BTreeMap<String, Vec<String>>,
    controls: Vec<String>,
    /// The rule that asked for approval: who may approve, and what must come
    /// first. An approval given under other conditions is not one under these.
    approval: Option<serde_json::Value>,
}

impl Terms {
    fn of(bundle: &AuthorityPolicyBundle, decision: &AuthorityDecision) -> Self {
        let rule = decision
            .matched_rule
            .as_deref()
            .and_then(|name| bundle.rules.iter().find(|rule| rule.name == name));
        Self {
            verdict: decision.verdict.clone(),
            sandbox_class: rule
                .and_then(|rule| rule.sandbox_class.clone())
                .unwrap_or_else(|| "local".into()),
            memory_scope: rule.and_then(|rule| rule.memory_scope.clone()),
            boundaries: decision.boundary_constraints.clone(),
            controls: decision.compensating_controls.clone(),
            approval: (decision.verdict == Verdict::Escalate)
                .then(|| serde_json::to_value((rule, &decision.required_next_steps)).ok())
                .flatten(),
        }
    }
    /// The effect was started under `self`. It may go on when it would be
    /// started the same way today. Other terms are other authority, and the
    /// executor cannot change them for a job that runs.
    fn stand_under(&self, now: &Terms) -> bool {
        let granted = match now.verdict {
            Verdict::Allow => true,
            Verdict::Escalate => now.approval.is_some() && now.approval == self.approval,
            Verdict::Deny => false,
        };
        granted
            && now.sandbox_class == self.sandbox_class
            && now.memory_scope == self.memory_scope
            && now.boundaries == self.boundaries
            && now.controls == self.controls
    }
}

/// For a decision whose question this engine never saw: it stands only under the
/// very policy the engine was made from.
pub(crate) fn unchanged(path: PathBuf, hash: String) -> Standing {
    let lock = crate::active_policy::lock_of(&path);
    let standing = Standing::while_true(move || {
        load(&path)
            .and_then(|bundle| PolicyAuthorityEngine::new(bundle).ok())
            .is_some_and(|engine| engine.bundle_hash == hash)
    });
    with(standing, lock)
}

fn with(standing: Standing, lock: Option<PathBuf>) -> Standing {
    match lock {
        Some(lock) => standing.locked_by(lock),
        None => standing,
    }
}

/// Holds while the policy at `path` still grants `asked` on the terms of
/// `decision`. A file that is gone or cannot be read grants nothing.
pub(crate) fn watch(
    path: PathBuf,
    asked: Arc<Asked>,
    bundle: &AuthorityPolicyBundle,
    decision: &AuthorityDecision,
) -> Standing {
    let was = Terms::of(bundle, decision);
    let lock = crate::active_policy::lock_of(&path);
    with(
        Standing::while_true(move || asked.again(&path).is_some_and(|now| was.stand_under(&now))),
        lock,
    )
}
