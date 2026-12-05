//! `sea-forge improve open | settle`: drive one improvement operation through the CEP authority on the
//! local Cell root (design section 7, DR-4). The logic is `sea_forge_authority::improvement`; this file
//! reads the policy, the world and the report, and prints the result.
//!
//! The contracts root and the contracts account's uid are not options here: they come from
//! `sea_forge_core::contract::contracts_root()` and the account lookup, which a release build never
//! lets the caller override.

use sea_forge_authority::cep::{CepAuthorityService, SettlementCriteria};
use sea_forge_authority::improvement::{self, OpenExtra, OpenParams, SettleParams};
use sea_forge_authority::{AuthorityPolicyBundle, PolicyAuthorityEngine};
use sea_forge_core::contract::Scope;
use sea_forge_core::errors::ForgeError;
use std::path::Path;

/// The Cell an improvement command runs against.
pub struct CellOptions<'a> {
    pub root: &'a Path,
    pub policy: &'a Path,
    /// `<name>=<path to the .sea file>`: the world the operation is pinned to.
    pub world: &'a str,
}

fn input(message: impl std::fmt::Display) -> ForgeError {
    ForgeError::Input(message.to_string())
}

fn with_service<T>(
    cell: &CellOptions<'_>,
    f: impl FnOnce(&CepAuthorityService<'_>, &str) -> Result<T, ForgeError>,
) -> Result<T, ForgeError> {
    let (name, path) = cell
        .world
        .split_once('=')
        .filter(|(n, p)| !n.is_empty() && !p.is_empty())
        .ok_or_else(|| input("--world must be <name>=<path to a .sea file>"))?;
    let (worlds, world_ref) = improvement::world_from_file(name, Path::new(path)).map_err(input)?;
    let bundle = AuthorityPolicyBundle::load(cell.policy)?;
    let engine = PolicyAuthorityEngine::new(bundle.clone())?;
    let service = CepAuthorityService {
        engine: &engine,
        bundle: &bundle,
        worlds: &worlds,
        root: cell.root,
        approval_ttl: time::Duration::hours(24),
        criteria: SettlementCriteria::default(),
    };
    f(&service, &world_ref)
}

pub struct OpenOptions<'a> {
    pub contract: &'a str,
    pub scope: &'a str,
    pub proposer: &'a str,
    pub verifier_sha256: &'a str,
    pub operation: Option<&'a str>,
    pub operation_type: &'a str,
    pub stated_class: Option<&'a str>,
    /// `<condition>=<ledger entry>` pairs.
    pub condition_receipts: &'a [String],
    /// A rollback: the operation it reverts and the cause.
    pub reverts: Option<(&'a str, &'a str)>,
    /// The operation type whose circuit-breaker hold a `decision_class_hold_clear` releases.
    pub clears_hold: Option<&'a str>,
}

/// `improve open`: prints `operation=<id>` and the decision. Exit 1 unless the decision is allow.
pub fn open(cell: &CellOptions<'_>, opts: &OpenOptions<'_>) -> Result<u8, ForgeError> {
    let scope = Scope::parse(opts.scope).map_err(input)?;
    let operation = match opts.operation {
        Some(id) => id.to_string(),
        None => {
            let nanos = sea_forge_core::timefmt::now().unix_timestamp_nanos();
            let tag = format!("{}:{nanos}:{}", opts.contract, std::process::id());
            // Only a unique label; the id carries no authority.
            let mut h: u64 = 0xcbf29ce484222325;
            for b in tag.bytes() {
                h = (h ^ u64::from(b)).wrapping_mul(0x100000001b3);
            }
            format!("improve-{}-{h:016x}", opts.contract)
        }
    };
    let mut receipts = std::collections::BTreeMap::new();
    for pair in opts.condition_receipts {
        let (name, entry) = pair
            .split_once('=')
            .filter(|(n, e)| !n.is_empty() && !e.is_empty())
            .ok_or_else(|| input("--condition-receipt must be <condition>=<ledger entry>"))?;
        receipts.insert(name.to_string(), entry.to_string());
    }
    let decision = with_service(cell, |service, world_ref| {
        improvement::open_with(
            service,
            &OpenParams {
                world_ref,
                operation_id: &operation,
                contract_id: opts.contract,
                scope: &scope,
                operation_type: opts.operation_type,
                stated_class: opts.stated_class,
                condition_receipts: &receipts,
                proposer: opts.proposer,
                verifier_sha256: opts.verifier_sha256,
            },
            &OpenExtra {
                reverts: opts.reverts,
                clears_hold: opts.clears_hold,
            },
        )
        .map_err(|e| input(format!("improve open refused: {e}")))
    })?;
    println!("operation={operation}");
    println!("verdict={:?}", decision.decision.verdict);
    for r in decision
        .decision
        .policy_refs
        .iter()
        .filter(|r| r.starts_with("contract:"))
    {
        println!("{r}");
    }
    if decision.decision.verdict == sea_forge_core::types::Verdict::Allow {
        Ok(0)
    } else {
        println!("reason={}", decision.decision.reason);
        Ok(1)
    }
}

pub struct SettleOptions<'a> {
    pub operation: &'a str,
    pub report: &'a Path,
    pub evaluator: &'a str,
    pub problem_key: Option<&'a str>,
    pub cause_hypothesis: &'a str,
    pub generation: &'a str,
    pub owner_minutes: f64,
    pub candidate_digest: Option<&'a str>,
}

/// Largest report read.
const MAX_REPORT_BYTES: u64 = 8 * 1024 * 1024;

/// `improve settle`: submits the report as evidence and settles with the residue. Prints
/// `disposition=accepted|rejected|escalated`; a refusal (fabricated report, same actor, unknown
/// operation) exits 1 and commits nothing.
pub fn settle(cell: &CellOptions<'_>, opts: &SettleOptions<'_>) -> Result<u8, ForgeError> {
    let meta = std::fs::metadata(opts.report)
        .map_err(|e| input(format!("{}: {e}", opts.report.display())))?;
    if meta.len() > MAX_REPORT_BYTES {
        return Err(input("the report is larger than 8 MiB"));
    }
    let bytes =
        std::fs::read(opts.report).map_err(|e| input(format!("{}: {e}", opts.report.display())))?;
    let done = with_service(cell, |service, _| {
        improvement::settle(
            service,
            &SettleParams {
                operation_id: opts.operation,
                evaluator: opts.evaluator,
                report: &bytes,
                problem_key: opts.problem_key.unwrap_or(opts.operation),
                cause_hypothesis: opts.cause_hypothesis,
                generation: opts.generation,
                owner_minutes: opts.owner_minutes,
                candidate_digest: opts.candidate_digest,
            },
        )
        .map_err(|e| input(format!("improve settle refused: {e}")))
    })?;
    println!("operation={}", opts.operation);
    println!("disposition={}", done.disposition);
    println!("final={}", done.outcome.final_status);
    println!("replayed={}", done.outcome.replayed);
    println!("residue_sha256={}", done.residue_sha256);
    if let Some(receipt) = &done.receipt {
        println!("receipt_envelope={}", receipt.envelope_id);
        println!("receipt_ledger_entry={}", receipt.ledger_entry);
    }
    for (claim, outcome) in &done.claims {
        println!("claim {claim}={}", outcome.name());
    }
    Ok(0)
}
