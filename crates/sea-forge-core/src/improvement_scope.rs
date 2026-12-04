//! Scope rules for improvement records and operations (spec #158 section 9, G10, DR-2, DR-5).
//!
//! One place decides three things: how a record's scope is read (a record with none reads as
//! `owner`), which records a question asked in a scope may see (its own plus `global`), and which
//! improvement operations are denied outright (`client_scope_unavailable` until S7's contained
//! labs exist; `library_activate` without global scope and global-or-owner evidence is a
//! `scope_violation`). THOTH and the authority both call these; neither re-implements them.

use crate::contract::{ContractError, Scope};
use std::collections::BTreeMap;
use std::fmt;

/// The operation type that activates a candidate into the shared `~/.agents` library.
pub const LIBRARY_ACTIVATE: &str = "library_activate";

/// Key in a record's tag map (`variation_tags`) that carries its scope.
pub const SCOPE_TAG: &str = "scope";

/// Why an operation is denied on scope grounds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScopeDenial {
    /// A client-scoped operation before S7's contained per-client labs exist.
    ClientScopeUnavailable,
    /// Library activation outside global scope, or citing client evidence.
    ScopeViolation(String),
}

impl ScopeDenial {
    /// The stable reason code.
    pub fn reason(&self) -> &'static str {
        match self {
            Self::ClientScopeUnavailable => "client_scope_unavailable",
            Self::ScopeViolation(_) => "scope_violation",
        }
    }
}

impl fmt::Display for ScopeDenial {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ClientScopeUnavailable => f.write_str(
                "client_scope_unavailable: client-scoped operations wait for contained per-client labs",
            ),
            Self::ScopeViolation(why) => write!(f, "scope_violation: {why}"),
        }
    }
}

impl std::error::Error for ScopeDenial {}

/// Read a record's scope. A missing scope reads as `owner` (DR-5); a present but unparsable one is
/// an error, so callers can fail closed instead of guessing.
pub fn read_scope(raw: Option<&str>) -> Result<Scope, ContractError> {
    raw.map_or(Ok(Scope::Owner), Scope::parse)
}

/// The scope a tagged record carries (see [`SCOPE_TAG`]).
pub fn scope_of_tags(tags: &BTreeMap<String, String>) -> Result<Scope, ContractError> {
    read_scope(tags.get(SCOPE_TAG).map(String::as_str))
}

/// True when a record in `record` scope may be seen by a question asked in `asked` scope:
/// the same scope, or `global`.
pub fn visible_in(record: &Scope, asked: &Scope) -> bool {
    record == asked || *record == Scope::Global
}

/// Gate one improvement operation on scope. `evidence` are the scopes of the evidence it cites.
pub fn check_operation(
    operation_type: &str,
    scope: &Scope,
    evidence: &[Scope],
) -> Result<(), ScopeDenial> {
    if matches!(scope, Scope::Client(_)) {
        return Err(ScopeDenial::ClientScopeUnavailable);
    }
    if operation_type == LIBRARY_ACTIVATE {
        if *scope != Scope::Global {
            return Err(ScopeDenial::ScopeViolation(format!(
                "library activation needs global scope, got {scope}"
            )));
        }
        if let Some(bad) = evidence.iter().find(|e| matches!(e, Scope::Client(_))) {
            return Err(ScopeDenial::ScopeViolation(format!(
                "library activation cites {bad} evidence"
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn client(id: &str) -> Scope {
        Scope::Client(id.into())
    }

    #[test]
    fn missing_scope_reads_as_owner() {
        assert_eq!(read_scope(None).unwrap(), Scope::Owner);
        assert_eq!(scope_of_tags(&BTreeMap::new()).unwrap(), Scope::Owner);
        assert!(read_scope(Some("nonsense")).is_err());
    }

    #[test]
    fn visibility_is_own_scope_plus_global() {
        let scopes = [Scope::Owner, Scope::Global, client("a"), client("b")];
        for asked in &scopes {
            for record in &scopes {
                let want = record == asked || *record == Scope::Global;
                assert_eq!(visible_in(record, asked), want, "{record} in {asked}");
            }
        }
    }

    #[test]
    fn client_operations_are_unavailable() {
        for op in ["improve_open", LIBRARY_ACTIVATE] {
            let denial = check_operation(op, &client("a"), &[]).unwrap_err();
            assert_eq!(denial.reason(), "client_scope_unavailable");
        }
    }

    #[test]
    fn library_activation_needs_global_scope_and_non_client_evidence() {
        assert!(check_operation(
            LIBRARY_ACTIVATE,
            &Scope::Global,
            &[Scope::Global, Scope::Owner]
        )
        .is_ok());
        for (scope, evidence) in [(Scope::Owner, vec![]), (Scope::Global, vec![client("a")])] {
            let denial = check_operation(LIBRARY_ACTIVATE, &scope, &evidence).unwrap_err();
            assert_eq!(denial.reason(), "scope_violation");
        }
        assert!(check_operation("improve_open", &Scope::Owner, &[client("a")]).is_ok());
    }
}
