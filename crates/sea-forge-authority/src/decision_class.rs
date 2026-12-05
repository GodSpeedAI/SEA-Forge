//! Decision triage by blast radius (spec #158 section 8, K10, DR-1, DR-6, DR-8).
//!
//! `policy/decision-classes.md` under the contracts root maps each operation type to a blast radius
//! and to the conditions under which it may be decided without the owner. The file is frozen like a
//! contract: owned by the contracts account, with a `MANIFEST.sha256` whose digest is recorded in
//! every decision made from it. Triage only raises: a missing or unverifiable file, an unknown
//! operation, a one-way class, a stated class above the policy's, a standing hold or a condition
//! without a settled claim all give [`Class::Owner`]. Nothing here can turn a deny or escalate into
//! an allow; the caller applies it to an allow only.

use sea_forge_core::contract::{
    contracts_root, parse_list_file, verify_frozen, ContractError, MANIFEST_FILE,
};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Directory under the contracts root that holds the frozen policy.
pub const POLICY_DIR: &str = "policy";
/// The policy file.
pub const POLICY_FILE: &str = "decision-classes.md";
/// Frontmatter `type:` of the policy file.
pub const POLICY_TYPE: &str = "godspeed-decision-classes";
/// Reason code of an escalation raised by triage.
pub const OWNER_CLASS: &str = "owner_class";
/// `policy_refs` entry of an automatic decision.
/// The operation type that clears a circuit-breaker hold. Always owner class, whatever the policy says.
pub const HOLD_CLEAR: &str = "decision_class_hold_clear";
pub const CLASS_AUTO_REF: &str = "class:auto";
/// `policy_refs` prefix recording the policy digest.
pub const POLICY_REF_PREFIX: &str = "decision-classes:";

/// The closed set of condition names (DR-6). `standing_authorization:<name>` is the open-ended
/// twelfth form, see [`is_condition`].
pub const CONDITIONS: [&str; 11] = [
    "disposition_supported",
    "regression_passed",
    "rollback_ref_present",
    "lab_only",
    "tests_not_weakened",
    "lockfile_patch_minor",
    "zero_callers_on_main",
    "reversible_toggle",
    "scope_narrowing",
    "within_spend_ceiling",
    "ci_green",
];
const STANDING_PREFIX: &str = "standing_authorization:";

/// Whether `name` is a condition the policy file may use.
pub fn is_condition(name: &str) -> bool {
    CONDITIONS.contains(&name)
        || name.strip_prefix(STANDING_PREFIX).is_some_and(|n| {
            !n.is_empty()
                && n.chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        })
}

/// Gauntlet's `BlastRadius` words (`gauntlet-domain` `values.rs`), in declaration order, which is
/// the order of a raise.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum BlastRadius {
    Contained,
    Local,
    CrossCutting,
    Irreversible,
}

impl BlastRadius {
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "contained" => Some(Self::Contained),
            "local" => Some(Self::Local),
            "cross_cutting" => Some(Self::CrossCutting),
            "irreversible" => Some(Self::Irreversible),
            _ => None,
        }
    }

    /// Two-way door: `contained` or `local` (G4-Q27).
    pub fn is_two_way(self) -> bool {
        self <= Self::Local
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassRow {
    pub blast_radius: BlastRadius,
    pub automatic_when: Vec<String>,
}

/// The loaded policy and the digest of the frozen directory it came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecisionClassPolicy {
    pub digest: String,
    pub rows: BTreeMap<String, ClassRow>,
}

/// What triage decided.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Class {
    Auto,
    Owner(String),
}

fn invalid(msg: impl Into<String>) -> ContractError {
    ContractError::Invalid(msg.into())
}

/// Parse the text of a policy file. Fails on an unknown blast radius, unknown condition, duplicate
/// or malformed operation, or a missing column.
pub fn parse_rows(text: &str) -> Result<BTreeMap<String, ClassRow>, ContractError> {
    let list = parse_list_file(text)?;
    if list.kind != POLICY_TYPE {
        return Err(invalid(format!("type must be {POLICY_TYPE}")));
    }
    for col in ["operation", "blast_radius", "automatic_when", "owner_when"] {
        if !list.headers.iter().any(|h| h == col) {
            return Err(invalid(format!("missing column `{col}`")));
        }
    }
    let mut rows = BTreeMap::new();
    for row in &list.rows {
        let op = row["operation"].trim().to_string();
        if op.is_empty() || !sea_forge_core::contract::valid_name(&op) {
            return Err(invalid(format!("operation {op:?} is not a plain name")));
        }
        let radius = BlastRadius::parse(row["blast_radius"].trim()).ok_or_else(|| {
            invalid(format!(
                "{op}: unknown blast_radius {:?}",
                row["blast_radius"]
            ))
        })?;
        let cell = row["automatic_when"].trim();
        let conditions: Vec<String> = if cell.is_empty() || cell == "none" {
            Vec::new()
        } else {
            cell.split(',').map(|c| c.trim().to_string()).collect()
        };
        if let Some(bad) = conditions.iter().find(|c| !is_condition(c)) {
            return Err(invalid(format!("{op}: unknown condition {bad:?}")));
        }
        let row = ClassRow {
            blast_radius: radius,
            automatic_when: conditions,
        };
        if rows.insert(op.clone(), row).is_some() {
            return Err(invalid(format!("operation {op} appears twice")));
        }
    }
    Ok(rows)
}

impl DecisionClassPolicy {
    /// Load `<root>/policy/decision-classes.md`, verifying the directory is frozen and owned by
    /// `owner_uid`.
    pub fn load_in(root: &Path, owner_uid: u32) -> Result<Self, ContractError> {
        let dir = root.join(POLICY_DIR);
        let digest = verify_frozen(&dir, Some(owner_uid))?;
        let path = dir.join(POLICY_FILE);
        let text = std::fs::read_to_string(&path).map_err(|e| ContractError::Io {
            context: format!("read {}", path.display()),
            source: e,
        })?;
        if !std::fs::read_to_string(dir.join(MANIFEST_FILE))
            .is_ok_and(|m| m.contains(&format!("  {POLICY_FILE}\n")))
        {
            return Err(invalid(format!(
                "{MANIFEST_FILE} does not list {POLICY_FILE}"
            )));
        }
        Ok(Self {
            digest,
            rows: parse_rows(&text)?,
        })
    }

    /// Load from the configured contracts root and account. `None` means no usable policy.
    pub fn load() -> Result<Self, String> {
        let uid = crate::contract_binding::account_uid().map_err(|e| e.to_string())?;
        Self::load_in(&contracts_root(), uid).map_err(|e| e.to_string())
    }

    pub fn policy_ref(&self) -> String {
        format!("{POLICY_REF_PREFIX}{}", self.digest)
    }
}

/// Classify one operation. `policy` is `None` when the file is missing or failed to verify: every
/// operation is then owner class. `stated` is the proposer's class, which can only raise.
/// `holds` are operation types under a circuit-breaker hold. `holds_condition` says whether the
/// request cites a settled claim of that name in its scope.
pub fn classify(
    policy: Option<&DecisionClassPolicy>,
    operation_type: &str,
    stated: Option<&str>,
    holds: &BTreeSet<String>,
    holds_condition: impl Fn(&str) -> bool,
) -> Class {
    if operation_type == HOLD_CLEAR {
        return Class::Owner("clearing a hold is the owner's decision".into());
    }
    let Some(policy) = policy else {
        return Class::Owner("no verified decision-class policy".into());
    };
    let Some(row) = policy.rows.get(operation_type) else {
        return Class::Owner(format!("{operation_type} is not in the policy"));
    };
    let effective = match stated {
        None => row.blast_radius,
        Some(s) => match BlastRadius::parse(s) {
            Some(s) => s.max(row.blast_radius),
            None => return Class::Owner(format!("stated class {s:?} is not a blast radius")),
        },
    };
    if !effective.is_two_way() {
        return Class::Owner(format!("{operation_type} is {effective:?} (one-way)"));
    }
    if holds.contains(operation_type) {
        return Class::Owner(format!("{operation_type} is under a circuit-breaker hold"));
    }
    if let Some(unmet) = row.automatic_when.iter().find(|c| !holds_condition(c)) {
        return Class::Owner(format!("condition {unmet} has no settled claim"));
    }
    Class::Auto
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "---\ntype: godspeed-decision-classes\n---\n\n| operation | blast_radius | automatic_when | owner_when |\n|---|---|---|---|\n| a | local | ci_green, standing_authorization:x | never |\n| b | irreversible | none | always |\n";

    #[test]
    fn rows_parse_and_unknowns_fail() {
        let rows = parse_rows(FILE).unwrap();
        assert_eq!(rows["a"].automatic_when.len(), 2);
        assert!(parse_rows(&FILE.replace("ci_green", "mood")).is_err());
        assert!(parse_rows(&FILE.replace("| local |", "| huge |")).is_err());
    }

    #[test]
    fn the_shipped_draft_has_the_fourteen_classes_and_one_way_rows_need_the_owner() {
        let rows = parse_rows(include_str!(
            "../../../docs/reference/decision-classes/decision-classes.md"
        ))
        .unwrap();
        assert_eq!(rows.len(), 14);
        for op in [
            "data_deletion",
            "contract_freeze",
            "convergence_deletion",
            "spend",
        ] {
            assert!(rows.contains_key(op), "{op}");
        }
        for (op, row) in &rows {
            if !row.blast_radius.is_two_way() {
                assert!(row.automatic_when.is_empty(), "{op} is one-way");
            }
        }
    }

    #[test]
    fn triage_only_raises() {
        let p = DecisionClassPolicy {
            digest: "d".into(),
            rows: parse_rows(FILE).unwrap(),
        };
        let none = BTreeSet::new();
        let yes = |_: &str| true;
        assert_eq!(classify(Some(&p), "a", None, &none, yes), Class::Auto);
        assert!(matches!(
            classify(None, "a", None, &none, yes),
            Class::Owner(_)
        ));
        assert!(matches!(
            classify(Some(&p), "zzz", None, &none, yes),
            Class::Owner(_)
        ));
        assert!(matches!(
            classify(Some(&p), "b", None, &none, yes),
            Class::Owner(_)
        ));
        assert!(matches!(
            classify(Some(&p), "a", Some("contained"), &none, yes),
            Class::Auto
        ));
        assert!(matches!(
            classify(Some(&p), "a", Some("cross_cutting"), &none, yes),
            Class::Owner(_)
        ));
        assert!(matches!(
            classify(Some(&p), "a", None, &none, |c| c != "ci_green"),
            Class::Owner(_)
        ));
        let held: BTreeSet<String> = ["a".to_string()].into();
        assert!(matches!(
            classify(Some(&p), "a", None, &held, yes),
            Class::Owner(_)
        ));
    }
}
