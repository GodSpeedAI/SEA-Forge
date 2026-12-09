//! Capability improvement from settled varied comparisons (#230, SPEC #201, Q30/Q37/Q40).
//!
//! Only `sea-forge-capability` records improvement, and only from settled experiment Tasks under
//! declared meaningful variation. An experiment Task's rounds are settled by `sea-forge-settlement`
//! (#228) into one authoritative comparison settlement per eligible comparison; this module turns a
//! campaign's settlements into the recorded [`CapabilityImprovement`].
//!
//! The accounting is Q37's: each **eligible** comparison counts exactly once in the denominator,
//! including the refused, failed, incomplete and inconclusive ones, and only a qualifying supportive
//! settlement enters the numerator. Retries and repeated execution of the same opportunity stay
//! within their original comparison and add no coverage and no unit. Promotion requires at least
//! three supporting settlements from **separate independent units** (each unit contributing at most
//! one) and a rate of at least 0.70. An exclusion leaves the denominator only with a recorded reason
//! under the frozen eligibility rules; an ineligible comparison with no recorded reason cannot be
//! silently dropped, so it stays in the denominator and blocks promotion.
//!
//! The record quotes its contributing settlements and the frozen rule so an operator can trace each
//! one, and reports the numerator, denominator, outcome breakdown and uncertainty at the level the
//! sample supports. Uncertainty names the declared independent sampling unit: a binomial interval
//! appears only for comparisons justified as independent with a common rate, shared tasks or
//! conditions are kept as whole groups with the group count reported, and a sample that cannot
//! support an interval is reported as uninformative with its limitation. Uncertainty never adds a
//! promotion gate.
//!
//! A linked loss of qualification (#223) removes the affected comparison, so current standing is
//! recomputed from the remaining evidence and the prior record stays readable: the assessment is a
//! pure function of its inputs.

use std::collections::BTreeSet;

use sea_forge_authority::evidence_chain::RecordRef;
use sea_forge_authority::qualification::{resolve_qualification, Qualification, QualificationFact};
use sea_forge_core::types::{
    CapabilityImprovement, CapabilityImprovementContribution, CapabilityImprovementExclusion,
    CapabilityImprovementUncertainty, ImprovementUncertaintyMethod,
};
use sea_forge_settlement::comparison::{
    account_comparisons, ComparisonOutcome, ComparisonSettlement, ExclusionReason,
};

use crate::promotion::{format_fixed, SCALE};

/// Version of the recorded capability-improvement shape.
pub const IMPROVEMENT_VERSION: &str = "cge.capability-improvement.v1";
/// The frozen Q30 floor: the least number of supporting independent units.
pub const MIN_SUPPORTING_UNITS: u64 = 3;
/// The frozen Q30/Q37 threshold: the least rate of supporting settlements, at six-decimal fixed point.
pub const MIN_RATE: i64 = 700_000;

/// Record a capability improvement from a campaign's settled comparisons (#230). Pure and total: the
/// same settlements and losses always produce the same record, and a linked loss removes the affected
/// comparison so standing is recomputed from the remaining evidence.
pub fn assess_improvement(
    comparisons: &[ComparisonSettlement],
    losses: &[QualificationFact],
) -> CapabilityImprovement {
    // 1. Drop comparisons whose evidence lost its qualification (#223). History is not rewritten; the
    //    remaining evidence is what stands.
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut counted: Vec<ComparisonSettlement> = Vec::new();
    let mut exclusions: Vec<CapabilityImprovementExclusion> = Vec::new();
    let mut ineligible_without_reason = false;
    for settlement in comparisons {
        if disqualified(settlement, losses) {
            continue;
        }
        // A retry (the same comparison identity) is one comparison: first occurrence wins.
        if !seen.insert(settlement.comparison.identity.as_str()) {
            continue;
        }
        if settlement.eligible {
            counted.push(settlement.clone());
        } else if !settlement.exclusions.is_empty() {
            // A recorded exclusion under the frozen eligibility rules leaves the denominator.
            exclusions.push(CapabilityImprovementExclusion {
                comparison: reference_label(&settlement.comparison),
                unit: settlement.independent_unit.clone(),
                outcome: outcome_name(settlement.outcome).into(),
                reason: exclusion_reason_name(settlement.exclusions[0].reason).into(),
            });
        } else {
            // Fail closed: without a recorded reason a comparison cannot be dropped, so it stays in
            // the denominator (never the numerator) and blocks promotion.
            ineligible_without_reason = true;
            let mut forced = settlement.clone();
            forced.eligible = true;
            counted.push(forced);
            exclusions.push(CapabilityImprovementExclusion {
                comparison: reference_label(&settlement.comparison),
                unit: settlement.independent_unit.clone(),
                outcome: outcome_name(settlement.outcome).into(),
                reason: "ineligible_without_recorded_reason".into(),
            });
        }
    }

    // 2. Q37 accounting over the counted comparisons (the #228 denominator): one entry per eligible
    //    comparison, only a supportive outcome in the numerator.
    let accounting = account_comparisons(&counted);
    let denominator = accounting.denominator;
    let supporting = accounting.supporting;
    let rate = rate_fixed(supporting, denominator);

    // 3. The supporting units (each at most one), the rules and the quoted contributions.
    let mut supporting_units: BTreeSet<String> = BTreeSet::new();
    let mut rules: BTreeSet<String> = BTreeSet::new();
    let mut contributing: Vec<CapabilityImprovementContribution> = Vec::new();
    for settlement in &counted {
        if settlement.outcome != ComparisonOutcome::Supported || !settlement.eligible {
            continue;
        }
        supporting_units.insert(settlement.independent_unit.clone());
        rules.insert(settlement.rule.clone());
        contributing.push(CapabilityImprovementContribution {
            settlement_id: settlement.settlement_id.clone(),
            comparison: reference_label(&settlement.comparison),
            unit: settlement.independent_unit.clone(),
            rule: settlement.rule.clone(),
            outcome: outcome_name(settlement.outcome).into(),
        });
    }
    contributing.sort_by(|a, b| {
        a.comparison
            .cmp(&b.comparison)
            .then_with(|| a.settlement_id.cmp(&b.settlement_id))
    });

    // 4. Promotion under the frozen rules.
    let mut reasons: Vec<String> = Vec::new();
    if denominator == 0 {
        reasons.push("no_eligible_comparisons".into());
    } else {
        if (supporting_units.len() as u64) < MIN_SUPPORTING_UNITS {
            reasons.push("fewer_than_three_supporting_units".into());
        }
        if rate < MIN_RATE {
            reasons.push("rate_below_threshold".into());
        }
    }
    if ineligible_without_reason {
        reasons.push("ineligible_without_recorded_reason".into());
    }
    reasons.sort();
    reasons.dedup();
    let promoted = reasons.is_empty();

    let independent_units = accounting.independent_units.clone();
    let uncertainty = uncertainty(denominator, supporting, rate, &independent_units);

    CapabilityImprovement {
        version: IMPROVEMENT_VERSION.into(),
        min_supporting_units: MIN_SUPPORTING_UNITS,
        min_rate: format_fixed(MIN_RATE),
        denominator,
        supporting,
        rate: format_fixed(rate),
        outcome_counts: accounting.outcome_counts,
        independent_units,
        supporting_units: supporting_units.into_iter().collect(),
        rules: rules.into_iter().collect(),
        contributing,
        exclusions,
        uncertainty,
        promoted,
        reasons,
    }
}

/// A comparison is disqualified when a recorded loss names its comparison reference or any of its
/// lineage references (#223).
fn disqualified(settlement: &ComparisonSettlement, losses: &[QualificationFact]) -> bool {
    if losses.is_empty() {
        return false;
    }
    std::iter::once(&settlement.comparison)
        .chain(settlement.lineage.iter())
        .any(|reference| {
            matches!(
                resolve_qualification(losses, reference),
                Qualification::Disqualified(_)
            )
        })
}

/// The rate of supporting settlements over the denominator, at six-decimal fixed point.
fn rate_fixed(supporting: u64, denominator: u64) -> i64 {
    if denominator == 0 {
        0
    } else {
        (supporting as i64) * SCALE / (denominator as i64)
    }
}

/// The uncertainty reported beside the rate. It names the declared independent sampling unit and never
/// gates promotion.
fn uncertainty(
    denominator: u64,
    supporting: u64,
    rate: i64,
    units: &[String],
) -> CapabilityImprovementUncertainty {
    let unit = if units.is_empty() {
        "(none declared)".to_string()
    } else {
        units.join(",")
    };
    let estimate = format_fixed(rate);
    let groups = units.len() as u64;
    if denominator < 2 {
        // An uninformative sample: show the counts and the limitation explicitly.
        return CapabilityImprovementUncertainty {
            unit,
            method: ImprovementUncertaintyMethod::Uninformative,
            level: format_fixed(0),
            estimate,
            lower: None,
            upper: None,
            groups,
            observations: denominator,
            limitation: Some(
                "fewer than two eligible comparisons; the sample cannot support an interval".into(),
            ),
            adds_promotion_gate: false,
        };
    }
    if groups == denominator {
        // Each comparison is its own independent unit. A binomial interval is reported only when the
        // normal approximation is suitable: a unanimous sample (all supported or none) has zero
        // observed variance, so the interval would be falsely precise and cannot cover the true rate.
        // Report the observed counts and the limitation instead.
        if supporting == 0 || supporting == denominator {
            return CapabilityImprovementUncertainty {
                unit,
                method: ImprovementUncertaintyMethod::Uninformative,
                level: format_fixed(0),
                estimate,
                lower: None,
                upper: None,
                groups,
                observations: denominator,
                limitation: Some(format!(
                    "a unanimous sample ({supporting} of {denominator}) cannot support a normal-approximation interval; the observed counts are reported without an interval"
                )),
                adds_promotion_gate: false,
            };
        }
        // A binomial interval over a common rate.
        let (lower, upper) = binomial_interval(supporting, denominator);
        return CapabilityImprovementUncertainty {
            unit,
            method: ImprovementUncertaintyMethod::Binomial,
            level: format_fixed(950_000),
            estimate,
            lower: Some(format_fixed(lower)),
            upper: Some(format_fixed(upper)),
            groups,
            observations: denominator,
            limitation: None,
            adds_promotion_gate: false,
        };
    }
    // Comparisons share an independent unit: preserve whole groups and report the group count.
    CapabilityImprovementUncertainty {
        unit,
        method: ImprovementUncertaintyMethod::WholeGroups,
        level: format_fixed(0),
        estimate,
        lower: None,
        upper: None,
        groups,
        observations: denominator,
        limitation: Some(
            "comparisons share an independent unit; whole groups are preserved and no interval is \
             reported"
                .into(),
        ),
        adds_promotion_gate: false,
    }
}

/// A normal-approximation (Wald) binomial proportion interval at the 0.95 level, in the six-decimal
/// fixed-point arithmetic the rest of the projection uses so a rebuild is deterministic. Returns the
/// lower and upper bounds in millionths, clamped to `[0, 1]`.
fn binomial_interval(supporting: u64, denominator: u64) -> (i64, i64) {
    const Z: i128 = 1_960_000; // z = 1.96 at six-decimal fixed point
    let n = denominator as i128;
    let scale = SCALE as i128;
    let p = supporting as i128 * scale / n;
    // SE = sqrt(p(1-p)/n), with p in millionths, so SE is in millionths too.
    let se = integer_sqrt(p * (scale - p) / n);
    let margin = Z * se / scale;
    (
        (p - margin).clamp(0, scale) as i64,
        (p + margin).clamp(0, scale) as i64,
    )
}

/// Integer square root by Newton's method; `value` is non-negative and bounded so the intermediate
/// products stay well inside `i128`.
fn integer_sqrt(value: i128) -> i128 {
    if value <= 0 {
        return 0;
    }
    let mut x = value;
    let mut y = (x + 1) / 2;
    while y < x {
        x = y;
        y = (x + value / x) / 2;
    }
    x
}

fn reference_label(reference: &RecordRef) -> String {
    format!(
        "{}:{}:{}@{}",
        reference.owner, reference.kind, reference.identity, reference.revision
    )
}

fn outcome_name(outcome: ComparisonOutcome) -> &'static str {
    match outcome {
        ComparisonOutcome::Supported => "supported",
        ComparisonOutcome::Contradicted => "contradicted",
        ComparisonOutcome::Unresolved => "unresolved",
        ComparisonOutcome::Refused => "refused",
        ComparisonOutcome::Failed => "failed",
        ComparisonOutcome::Incomplete => "incomplete",
        ComparisonOutcome::Inconclusive => "inconclusive",
        ComparisonOutcome::Ineligible => "ineligible",
    }
}

fn exclusion_reason_name(reason: ExclusionReason) -> &'static str {
    match reason {
        ExclusionReason::Refused => "refused",
        ExclusionReason::Failed => "failed",
        ExclusionReason::Incomplete => "incomplete",
        ExclusionReason::Inconclusive => "inconclusive",
        ExclusionReason::MissingPair => "missing_pair",
        ExclusionReason::BudgetExhausted => "budget_exhausted",
        ExclusionReason::Ineligible => "ineligible",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integer_sqrt_is_exact_and_bounded() {
        assert_eq!(integer_sqrt(0), 0);
        assert_eq!(integer_sqrt(1), 1);
        assert_eq!(integer_sqrt(15), 3);
        assert_eq!(integer_sqrt(16), 4);
        assert_eq!(integer_sqrt(10_000_000_000_000), 3_162_277); // floor(sqrt(1e13))
    }

    #[test]
    fn a_full_sample_keeps_the_interval_around_the_estimate() {
        let (lower, upper) = binomial_interval(3, 4);
        assert!(lower <= 750_000 && 750_000 <= upper);
        assert_eq!(upper, SCALE);
    }
}
