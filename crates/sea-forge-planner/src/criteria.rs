use sea_forge_core::{errors::ForgeError, ids::random_id, types::*, RECORD_VERSION};
use sea_forge_ledger::types::hash_canonical;
use std::collections::BTreeMap;

use crate::templates::PlanTemplate;

/// Compute the canonical SHA-256 of a `SettlementCriteria` value.
pub fn compute_criteria_sha256(criteria: &SettlementCriteria) -> Result<String, ForgeError> {
    hash_canonical(criteria)
}

/// Compute the canonical SHA-256 of a `SettlementCriteriaRecord` excluding only
/// the `criteria_record_hash` field.
pub fn compute_record_hash(record: &SettlementCriteriaRecord) -> Result<String, ForgeError> {
    let mut copy = record.clone();
    copy.criteria_record_hash.clear();
    hash_canonical(&copy)
}

/// Derive a `SettlementCriteriaRecord` from an `Intent`, reusing the Intent as
/// the origin. This is the default path for planner-built plans; no
/// JobContract is synthesized.
pub fn derive_from_intent(
    intent: &Intent,
    item: &PlanItem,
    actor_ref: &str,
    declared_at: &str,
) -> Result<SettlementCriteriaRecord, ForgeError> {
    let criteria_id = random_id("crit")?;
    let criteria = item.settlement_criteria.clone();
    let criteria_sha256 = compute_criteria_sha256(&criteria)?;
    let origin = OriginRef {
        kind: OriginRefKind::Intent,
        reference: intent.intent_id.clone(),
        sha256: hash_canonical(intent)?,
        role: OriginRole::DesiredResult,
        evidence_refs: vec![],
        domain_model_ref: None,
    };
    let mut record = SettlementCriteriaRecord {
        version: RECORD_VERSION.into(),
        criteria_id,
        criteria,
        origin_refs: vec![origin],
        derivation: CriteriaDerivation {
            method: DerivationMethod::DeterministicPlanner,
            actor_ref: actor_ref.into(),
            producer_ref: None,
            rationale: format!(
                "criteria for '{}' derived from intent '{}'",
                item.name, intent.summary
            ),
        },
        declared_at: declared_at.into(),
        criteria_sha256,
        criteria_record_hash: String::new(),
    };
    record.criteria_record_hash = compute_record_hash(&record)?;
    Ok(record)
}

/// Derive a `SettlementCriteriaRecord` from a `PlanTemplate` plus its
/// originating `Intent`. Reuses the immutable template version and the Intent
/// as origins; template-level `origin_refs` are included when present.
pub fn derive_from_template(
    template: &PlanTemplate,
    item: &PlanItem,
    intent: &Intent,
    actor_ref: &str,
    declared_at: &str,
) -> Result<SettlementCriteriaRecord, ForgeError> {
    let criteria_id = random_id("crit")?;
    let criteria = item.settlement_criteria.clone();
    let criteria_sha256 = compute_criteria_sha256(&criteria)?;
    let template_ref = format!("{}@{}", template.name, template.version);
    let mut origin_refs = vec![
        OriginRef {
            kind: OriginRefKind::Intent,
            reference: intent.intent_id.clone(),
            sha256: hash_canonical(intent)?,
            role: OriginRole::DesiredResult,
            evidence_refs: vec![],
            domain_model_ref: None,
        },
        OriginRef {
            kind: OriginRefKind::PlanTemplate,
            reference: template_ref.clone(),
            sha256: hash_canonical(template)?,
            role: OriginRole::AcceptanceSource,
            evidence_refs: vec![],
            domain_model_ref: None,
        },
    ];
    for origin in &template.origin_refs {
        origin_refs.push(origin.clone());
    }
    origin_refs.sort_by(|left, right| left.reference.cmp(&right.reference));
    let mut record = SettlementCriteriaRecord {
        version: RECORD_VERSION.into(),
        criteria_id,
        criteria,
        origin_refs,
        derivation: CriteriaDerivation {
            method: DerivationMethod::PlanTemplate,
            actor_ref: actor_ref.into(),
            producer_ref: Some(template_ref.clone()),
            rationale: format!(
                "criteria for '{}' instantiated from template '{}'",
                item.name, template_ref
            ),
        },
        declared_at: declared_at.into(),
        criteria_sha256,
        criteria_record_hash: String::new(),
    };
    record.criteria_record_hash = compute_record_hash(&record)?;
    Ok(record)
}

/// Lookup interface for criteria records used during verification.
pub trait CriteriaLookup {
    fn lookup(&self, criteria_id: &str) -> Option<SettlementCriteriaRecord>;
}

impl CriteriaLookup for BTreeMap<String, SettlementCriteriaRecord> {
    fn lookup(&self, criteria_id: &str) -> Option<SettlementCriteriaRecord> {
        self.get(criteria_id).cloned()
    }
}

impl CriteriaLookup for Vec<SettlementCriteriaRecord> {
    fn lookup(&self, criteria_id: &str) -> Option<SettlementCriteriaRecord> {
        self.iter()
            .find(|record| record.criteria_id == criteria_id)
            .cloned()
    }
}

/// Resolver for desired-outcome concept refs (§7.5). Verifies that a
/// `reference` names a Desired Outcome Criterion entity in the validated model
/// identified by `domain_model_ref`, and that the model hash matches.
/// The planner does not hard-couple to the self-model crate; callers inject
/// this resolver at plan-commit time.
pub trait DesiredOutcomeResolver {
    fn verify_desired_outcome(
        &self,
        reference: &str,
        domain_model_ref: &str,
        model_sha256: &str,
    ) -> Result<(), ForgeError>;
}

/// Fail-closed resolver: rejects all desired-outcome refs. Used when no
/// validated model is loaded. Ensures desired-outcome refs cannot pass
/// verification without a real model backing them (§10.4).
pub struct NoModelResolver;

impl DesiredOutcomeResolver for NoModelResolver {
    fn verify_desired_outcome(
        &self,
        _reference: &str,
        _domain_model_ref: &str,
        _model_sha256: &str,
    ) -> Result<(), ForgeError> {
        Err(ForgeError::Plan {
            class: "criteria_provenance_error",
            message: "desired_outcome origin ref requires a validated model resolver".into(),
        })
    }
}

/// Resolver backed by one validated domain model's real concept set and hash
/// (§7.5/§10.4, audit remediation Task 12). Constructed by callers from a
/// validated `DomainModelRef` — e.g. Task 11's self-model seed — never
/// fabricated. `domain_model_ref`/`model_sha256` are the expected verified
/// identity/hash; `concept_refs` is the model's full known-concept set (used
/// to distinguish "unknown concept" from "known concept, wrong class");
/// `desired_outcome_concept_refs` is the subset of `concept_refs` that are
/// legitimately usable as a desired-outcome reference (e.g. "Desired Outcome
/// Criterion"). The planner still does not hard-couple to any specific model
/// source — this struct only holds already-verified values handed to it.
pub struct SeedModelResolver {
    pub domain_model_ref: String,
    pub model_sha256: String,
    pub concept_refs: Vec<String>,
    pub desired_outcome_concept_refs: Vec<String>,
}

impl DesiredOutcomeResolver for SeedModelResolver {
    fn verify_desired_outcome(
        &self,
        reference: &str,
        domain_model_ref: &str,
        model_sha256: &str,
    ) -> Result<(), ForgeError> {
        if domain_model_ref != self.domain_model_ref {
            return Err(ForgeError::Plan {
                class: "criteria_provenance_error",
                message: format!(
                    "desired_outcome domain_model_ref '{domain_model_ref}' does not match the resolver's validated model '{}'",
                    self.domain_model_ref
                ),
            });
        }
        if model_sha256 != self.model_sha256 {
            return Err(ForgeError::Plan {
                class: "criteria_provenance_error",
                message: format!(
                    "desired_outcome model hash drift for '{domain_model_ref}': declared={model_sha256} verified={}",
                    self.model_sha256
                ),
            });
        }
        if !self.concept_refs.iter().any(|c| c == reference) {
            return Err(ForgeError::Plan {
                class: "criteria_provenance_error",
                message: format!(
                    "desired_outcome reference '{reference}' is not a known concept in '{domain_model_ref}'"
                ),
            });
        }
        if !self
            .desired_outcome_concept_refs
            .iter()
            .any(|c| c == reference)
        {
            return Err(ForgeError::Plan {
                class: "criteria_provenance_error",
                message: format!(
                    "desired_outcome reference '{reference}' is a known concept but not a Desired Outcome Criterion"
                ),
            });
        }
        Ok(())
    }
}

/// Verify desired-outcome origin refs in a criteria record through the resolver.
/// Each `DesiredOutcome` ref MUST have a `domain_model_ref` and MUST resolve.
pub fn verify_desired_outcome_refs(
    record: &SettlementCriteriaRecord,
    resolver: &impl DesiredOutcomeResolver,
) -> Result<(), ForgeError> {
    for origin in &record.origin_refs {
        if origin.kind == OriginRefKind::DesiredOutcome {
            let dmr = origin
                .domain_model_ref
                .as_deref()
                .ok_or_else(|| ForgeError::Plan {
                    class: "criteria_provenance_error",
                    message: format!(
                        "desired_outcome origin ref in {} missing required domain_model_ref",
                        record.criteria_id
                    ),
                })?;
            resolver.verify_desired_outcome(&origin.reference, dmr, &origin.sha256)?;
        }
    }
    Ok(())
}

/// Whether an item that declares no criterion is a planning error (DR-7,
/// design 0b). Flipped on in S6 (0b); a warning-only release preceded it.
pub const NO_CRITERION_IS_ERROR: bool = true;

/// Warning class emitted for an item that declares no settlement criterion.
pub const NO_CRITERION: &str = "no_criterion";

/// A non-fatal finding from plan criteria validation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CriteriaWarning {
    pub class: &'static str,
    pub plan_item_id: String,
    pub message: String,
}

/// `no_criterion` finding for one item, or `None` when it declares one.
///
/// Stages and milestones are structural: they run nothing and are never
/// settled, so they are exempt. Every other kind is judged by a run or a
/// person and must declare what it is judged against.
pub fn no_criterion_warning(item: &PlanItem) -> Option<CriteriaWarning> {
    if matches!(item.item_kind, ItemKind::Stage | ItemKind::Milestone)
        || item.settlement_criteria.declares_criterion()
    {
        return None;
    }
    Some(CriteriaWarning {
        class: NO_CRITERION,
        plan_item_id: item.plan_item_id.clone(),
        message: format!(
            "plan item {} declares no settlement criterion; a completed run of it \
             settles as escalated (no_criterion) and is held for review",
            item.plan_item_id
        ),
    })
}

/// Warnings for every item of a plan. With `NO_CRITERION_IS_ERROR` set, the
/// first such item is returned as an error instead.
pub fn plan_criteria_warnings(plan: &CasePlan) -> Result<Vec<CriteriaWarning>, ForgeError> {
    let warnings: Vec<_> = plan.items.iter().filter_map(no_criterion_warning).collect();
    if NO_CRITERION_IS_ERROR {
        if let Some(first) = warnings.first() {
            return Err(ForgeError::Plan {
                class: NO_CRITERION,
                message: format!(
                    "plan item {} declares no settlement criterion; declare one \
                     (for example require_exit_zero) before planning it",
                    first.plan_item_id
                ),
            });
        }
    }
    Ok(warnings)
}

/// Verify a PlanItem's settlement criteria provenance.
///
/// - `settlement_criteria_ref` must be present and resolve.
/// - The embedded criteria snapshot must hash to the record's `criteria_sha256`.
/// - Every `OriginRef` must be non-empty and have a hash.
pub fn verify_item_criteria(
    item: &PlanItem,
    lookup: &impl CriteriaLookup,
) -> Result<SettlementCriteriaRecord, ForgeError> {
    let criteria_ref = item
        .settlement_criteria_ref
        .as_deref()
        .ok_or_else(|| ForgeError::Plan {
            class: "criteria_provenance_error",
            message: format!(
                "plan item {} has no settlement_criteria_ref",
                item.plan_item_id
            ),
        })?;
    if criteria_ref.is_empty() {
        return Err(ForgeError::Plan {
            class: "criteria_provenance_error",
            message: format!(
                "plan item {} has an empty settlement_criteria_ref",
                item.plan_item_id
            ),
        });
    }
    let record = lookup
        .lookup(criteria_ref)
        .ok_or_else(|| ForgeError::Plan {
            class: "criteria_provenance_error",
            message: format!(
                "criteria record {criteria_ref} not found for plan item {}",
                item.plan_item_id
            ),
        })?;
    let expected = compute_criteria_sha256(&item.settlement_criteria)?;
    if record.criteria_sha256 != expected {
        return Err(ForgeError::Plan {
            class: "criteria_provenance_error",
            message: format!(
                "embedded criteria snapshot for {} does not match criteria_sha256",
                item.plan_item_id
            ),
        });
    }
    if record.origin_refs.is_empty() {
        return Err(ForgeError::Plan {
            class: "criteria_provenance_error",
            message: format!("criteria record {} has no origin_refs", record.criteria_id),
        });
    }
    for origin in &record.origin_refs {
        if origin.reference.is_empty() || origin.sha256.is_empty() {
            return Err(ForgeError::Plan {
                class: "criteria_provenance_error",
                message: format!(
                    "incomplete origin ref in criteria record {}",
                    record.criteria_id
                ),
            });
        }
    }
    Ok(record)
}

/// Verify every PlanItem that has a `settlement_criteria_ref`.
/// Items without a ref are treated as legacy-unattributed and are skipped.
/// Desired-outcome refs are rejected (fail-closed) because no model resolver
/// is available; use `verify_plan_criteria_with_resolver` for ADLC/ODI plans.
pub fn verify_plan_criteria(
    plan: &CasePlan,
    lookup: &impl CriteriaLookup,
) -> Result<Vec<SettlementCriteriaRecord>, ForgeError> {
    verify_plan_criteria_with_resolver(plan, lookup, &NoModelResolver)
}

/// Verify plan criteria with a desired-outcome resolver (§7.5/§10.4).
/// Each item's criteria record is resolved and verified; desired-outcome
/// origin refs are checked through the resolver before authority and before
/// any execution side effects.
pub fn verify_plan_criteria_with_resolver(
    plan: &CasePlan,
    lookup: &impl CriteriaLookup,
    resolver: &impl DesiredOutcomeResolver,
) -> Result<Vec<SettlementCriteriaRecord>, ForgeError> {
    let mut records = Vec::new();
    for item in &plan.items {
        if item.settlement_criteria_ref.is_none() {
            continue;
        }
        let record = verify_item_criteria(item, lookup)?;
        verify_desired_outcome_refs(&record, resolver)?;
        records.push(record)
    }
    Ok(records)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn demo_intent() -> Intent {
        Intent {
            intent_id: "int_abcdef".into(),
            summary: "generate and validate sea model".into(),
            actor_id: "entity".into(),
            process_id: "process".into(),
            created_at: "2026-07-13T00:00:00Z".into(),
        }
    }

    fn demo_item() -> PlanItem {
        PlanItem {
            external_ref: None,
            plan_item_id: "item_01".into(),
            name: "generate_and_validate".into(),
            operations: vec![],
            entry_criteria: vec![],
            entry_criteria_mode: Default::default(),
            exit_criteria: vec![],
            settlement_criteria: SettlementCriteria {
                require_exit_zero: true,
                required_artifacts: vec!["model.sea".into()],
                stdout_must_contain: Some("valid".into()),
                ..Default::default()
            },
            settlement_criteria_ref: None,
            item_kind: ItemKind::SandboxedTask,
            sandbox_class: None,
            parent_stage: None,
            markers: Default::default(),
            max_instances: 1,
            depends_on: vec![],
            environment: None,
            proposed_by: None,
        }
    }

    #[test]
    fn criteria_hash_is_deterministic() {
        let item = demo_item();
        let a = compute_criteria_sha256(&item.settlement_criteria).unwrap();
        let b = compute_criteria_sha256(&item.settlement_criteria).unwrap();
        assert!(!a.is_empty());
        assert_eq!(a, b);
    }

    #[test]
    fn derived_record_hashes_to_itself() {
        let intent = demo_intent();
        let item = demo_item();
        let record = derive_from_intent(&intent, &item, "entity", "2026-07-13T00:00:00Z").unwrap();
        assert_eq!(
            record.criteria_record_hash,
            compute_record_hash(&record).unwrap()
        );
        assert!(!record.origin_refs.is_empty());
    }
}
