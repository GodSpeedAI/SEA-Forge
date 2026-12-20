//! The closed 12-04 decision-rule set, implemented once in the settlement owner.
//!
//! Nothing calls these rules from a product path yet: the golden vectors in
//! `tests/experiment_rules.rs` are the contract. Every rule validates its own
//! frozen parameters before it evaluates and returns a decision with its basis.
//! Missing required input leaves the rule [`RuleDecision::Unresolved`] and names
//! what was missing. Report-only metrics (McNemar and the bootstrap interval)
//! are carried beside the decision and can never change it.
//!
//! The documented parameters — margin `.05` at a one-sided `.90` level, a `.90`
//! maximum static ratio, a 2-of-3 regression majority and 10,000 resamples — are
//! examples in the vectors, not defaults. Each comparison supplies its own
//! approved parameters.

use std::collections::HashMap;
use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The most repeats a frozen regression rule may require. A bound, not a default.
pub const MAX_REPEATS: u32 = 100;
/// The most bootstrap resamples one evaluation may request. A bound, not a default.
pub const MAX_RESAMPLES: u32 = 1_000_000;
/// The most comparison tasks a frozen paired rule may require. A bound, not a default.
pub const MAX_MIN_TASKS: u32 = 1_000_000;

/// A rule parameter set was invalid or out of scope. Evaluation is refused; the
/// caller must supply a valid frozen parameter set rather than have one guessed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvalidParameters(pub String);

impl fmt::Display for InvalidParameters {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for InvalidParameters {}

/// The decision a rule returns. `Unresolved` always names what was missing so
/// absence is never mistaken for success.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleDecision {
    Supported,
    Contradicted,
    Unresolved { missing: Vec<String> },
}

/// How many of its repeats one paired task passed in each arm. Its score in an arm is that share, so a
/// task that passes sometimes counts for what it is instead of flipping a vote. `None` is a missing
/// round, which makes the pair unavailable rather than silently dropping it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairedResult {
    pub task_id: String,
    pub repeats: u32,
    pub baseline_passes: Option<u32>,
    pub candidate_passes: Option<u32>,
}

impl PairedResult {
    /// Candidate share minus baseline share, when both arms were observed and the counts are possible.
    fn difference(&self) -> Option<f64> {
        let (baseline, candidate) = (self.baseline_passes?, self.candidate_passes?);
        (self.repeats > 0 && baseline <= self.repeats && candidate <= self.repeats)
            .then(|| (f64::from(candidate) - f64::from(baseline)) / f64::from(self.repeats))
    }
}

/// One regression task's recorded rounds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegressionTask {
    pub task_id: String,
    pub passes: Option<u32>,
    pub repeats: Option<u32>,
}

/// A declared reviewer's judgment, as an input to `human_judgment`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HumanJudgment {
    pub reviewer: String,
    pub decision: RuleDecision,
}

/// The input a rule evaluates. The variant must match the rule variant.
pub enum RuleInput<'a> {
    Paired {
        pairs: &'a [PairedResult],
        budget_exhausted: bool,
    },
    Static {
        baseline: Option<f64>,
        candidate: Option<f64>,
    },
    Regression {
        tasks: &'a [RegressionTask],
    },
    Reference {
        quote: Option<&'a str>,
        document: Option<&'a [u8]>,
    },
    Fields {
        document: Option<&'a Value>,
    },
    Human {
        judgment: Option<&'a HumanJudgment>,
    },
}

/// A report-only metric. These are recorded beside the decision and are never
/// consulted to produce it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "metric", rename_all = "snake_case")]
pub enum ReportMetric {
    PairedDifference {
        estimate: f64,
        lower: f64,
        upper: f64,
        level: f64,
        seed: u64,
        resamples: u32,
    },
    Mcnemar {
        baseline_only: u64,
        candidate_only: u64,
        p_value: f64,
    },
    StaticRatio {
        ratio: f64,
    },
}

/// A rule's decision, its deterministic basis, and its report-only metrics.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RuleEvaluation {
    pub decision: RuleDecision,
    pub basis: Vec<String>,
    pub report: Vec<ReportMetric>,
}

/// The six fixed decision rules from the 12-04 specification.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "rule", rename_all = "snake_case")]
pub enum Rule {
    #[serde(rename = "paired_noninferiority")]
    PairedNonInferiority {
        margin: f64,
        level: f64,
        seed: u64,
        resamples: u32,
        /// The minimum usable comparison tasks, declared by the rule. The frozen
        /// protocol value is 30; below it the rule cannot decide a pass rate.
        min_tasks: u32,
    },
    #[serde(rename = "static_ratio")]
    StaticRatio { max: f64 },
    #[serde(rename = "regression_majority")]
    RegressionMajority { min_passes: u32, repeats: u32 },
    #[serde(rename = "reference_match")]
    ReferenceMatch { source_sha256: String },
    #[serde(rename = "fields_present")]
    FieldsPresent { required: Vec<String> },
    #[serde(rename = "human_judgment")]
    HumanJudgment { reviewer: String },
}

impl Rule {
    /// The canonical rule name. A name outside this set is refused at freeze.
    pub fn name(&self) -> &'static str {
        match self {
            Self::PairedNonInferiority { .. } => "paired_noninferiority",
            Self::StaticRatio { .. } => "static_ratio",
            Self::RegressionMajority { .. } => "regression_majority",
            Self::ReferenceMatch { .. } => "reference_match",
            Self::FieldsPresent { .. } => "fields_present",
            Self::HumanJudgment { .. } => "human_judgment",
        }
    }

    /// Validate the frozen parameters before any evaluation. An invalid set is
    /// refused rather than defaulted.
    pub fn validate(&self) -> Result<(), InvalidParameters> {
        match self {
            Self::PairedNonInferiority {
                margin,
                level,
                resamples,
                min_tasks,
                ..
            } => {
                require_finite_in("margin", *margin, 0.0, 1.0, false, true)?;
                require_finite_in("level", *level, 0.5, 1.0, false, false)?;
                if *resamples == 0 || *resamples > MAX_RESAMPLES {
                    return Err(invalid(format!(
                        "resamples must be 1..={MAX_RESAMPLES}, got {resamples}"
                    )));
                }
                if *min_tasks == 0 || *min_tasks > MAX_MIN_TASKS {
                    return Err(invalid(format!(
                        "min_tasks must be 1..={MAX_MIN_TASKS}, got {min_tasks}"
                    )));
                }
                Ok(())
            }
            Self::StaticRatio { max } => require_finite_in("max", *max, 0.0, 1.0, false, true),
            Self::RegressionMajority {
                min_passes,
                repeats,
            } => {
                if *repeats == 0 || *repeats > MAX_REPEATS {
                    return Err(invalid(format!(
                        "repeats must be 1..={MAX_REPEATS}, got {repeats}"
                    )));
                }
                if *min_passes == 0 || *min_passes > *repeats {
                    return Err(invalid(format!(
                        "min_passes must be 1..={repeats}, got {min_passes}"
                    )));
                }
                Ok(())
            }
            Self::ReferenceMatch { source_sha256 } => {
                if !is_sha256_hex(source_sha256) {
                    return Err(invalid(format!(
                        "source_sha256 must be 64 lowercase hex digits, got {source_sha256:?}"
                    )));
                }
                Ok(())
            }
            Self::FieldsPresent { required } => {
                if required.is_empty() {
                    return Err(invalid("required fields must not be empty".into()));
                }
                if required.iter().any(|field| field.trim().is_empty()) {
                    return Err(invalid(
                        "required fields must not contain empty names".into(),
                    ));
                }
                Ok(())
            }
            Self::HumanJudgment { reviewer } => {
                if reviewer.trim().is_empty() {
                    return Err(invalid("reviewer must not be empty".into()));
                }
                Ok(())
            }
        }
    }

    /// Validate the parameters, then evaluate the matching input.
    pub fn evaluate(&self, input: &RuleInput<'_>) -> Result<RuleEvaluation, InvalidParameters> {
        self.validate()?;
        match (self, input) {
            (
                Self::PairedNonInferiority {
                    margin,
                    level,
                    seed,
                    resamples,
                    min_tasks,
                },
                RuleInput::Paired {
                    pairs,
                    budget_exhausted,
                },
            ) => Ok(evaluate_paired(
                *margin,
                *level,
                *seed,
                *resamples,
                *min_tasks,
                pairs,
                *budget_exhausted,
            )),
            (
                Self::StaticRatio { max },
                RuleInput::Static {
                    baseline,
                    candidate,
                },
            ) => Ok(evaluate_static(*max, *baseline, *candidate)),
            (
                Self::RegressionMajority {
                    min_passes,
                    repeats,
                },
                RuleInput::Regression { tasks },
            ) => Ok(evaluate_regression(*min_passes, *repeats, tasks)),
            (Self::ReferenceMatch { source_sha256 }, RuleInput::Reference { quote, document }) => {
                Ok(evaluate_reference(source_sha256, *quote, *document))
            }
            (Self::FieldsPresent { required }, RuleInput::Fields { document }) => {
                Ok(evaluate_fields(required, *document))
            }
            (Self::HumanJudgment { reviewer }, RuleInput::Human { judgment }) => {
                Ok(evaluate_human(reviewer, *judgment))
            }
            _ => Err(invalid(format!(
                "rule {} does not accept this input shape",
                self.name()
            ))),
        }
    }
}

fn invalid(message: String) -> InvalidParameters {
    InvalidParameters(message)
}

/// Require `value` finite and inside `(low, high)` (or `[low, high]` when the
/// corresponding bound is inclusive).
fn require_finite_in(
    name: &str,
    value: f64,
    low: f64,
    high: f64,
    low_inclusive: bool,
    high_inclusive: bool,
) -> Result<(), InvalidParameters> {
    if !value.is_finite() {
        return Err(invalid(format!("{name} must be finite, got {value}")));
    }
    let above_low = if low_inclusive {
        value >= low
    } else {
        value > low
    };
    let below_high = if high_inclusive {
        value <= high
    } else {
        value < high
    };
    if !above_low || !below_high {
        return Err(invalid(format!(
            "{name} must be in ({low}, {high}), got {value}"
        )));
    }
    Ok(())
}

fn is_sha256_hex(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
}

fn unresolved(missing: Vec<String>) -> RuleEvaluation {
    RuleEvaluation {
        decision: RuleDecision::Unresolved { missing },
        basis: Vec::new(),
        report: Vec::new(),
    }
}

fn evaluate_paired(
    margin: f64,
    level: f64,
    seed: u64,
    resamples: u32,
    min_tasks: u32,
    pairs: &[PairedResult],
    budget_exhausted: bool,
) -> RuleEvaluation {
    if budget_exhausted {
        return unresolved(vec![
            "experiment budget exhausted before a decisive result".into()
        ]);
    }
    if pairs.is_empty() {
        return unresolved(vec!["comparison pairs".into()]);
    }
    let mut missing = Vec::new();
    let mut conflicts: Vec<String> = Vec::new();
    // One observation per task_id: a repeated row must not get extra weight in
    // the bootstrap. A repeated task with conflicting results is refused rather
    // than silently resolved to whichever row was seen first.
    let mut observed: Vec<&PairedResult> = Vec::with_capacity(pairs.len());
    let mut seen: HashMap<&str, usize> = HashMap::with_capacity(pairs.len());
    for pair in pairs {
        match (pair.baseline_passes, pair.candidate_passes) {
            (Some(_), Some(_)) if pair.difference().is_none() => {
                missing.push(format!("task {} possible pass counts", pair.task_id));
            }
            (Some(_), Some(_)) => {
                if let Some(&position) = seen.get(pair.task_id.as_str()) {
                    if observed[position] != pair && !conflicts.contains(&pair.task_id) {
                        conflicts.push(pair.task_id.clone());
                    }
                } else {
                    seen.insert(pair.task_id.as_str(), observed.len());
                    observed.push(pair);
                }
            }
            (baseline, candidate) => {
                if baseline.is_none() {
                    missing.push(format!("task {} baseline result", pair.task_id));
                }
                if candidate.is_none() {
                    missing.push(format!("task {} candidate result", pair.task_id));
                }
            }
        }
    }
    if !missing.is_empty() {
        return unresolved(missing);
    }
    if !conflicts.is_empty() {
        return unresolved(
            conflicts
                .into_iter()
                .map(|task| format!("task {task} conflicting results"))
                .collect(),
        );
    }
    if observed.len() < min_tasks as usize {
        return unresolved(vec![format!("comparison tasks (min_tasks={min_tasks})")]);
    }

    let differences: Vec<f64> = observed.iter().filter_map(|p| p.difference()).collect();
    let (estimate, lower, upper) = paired_bootstrap(&differences, seed, resamples, level);
    let basis = vec![
        format!("paired_tasks:{}", observed.len()),
        format!("bootstrap:seed={seed}"),
        format!("bootstrap:resamples={resamples}"),
        format!("estimate:{estimate:.6}"),
        format!("lower:{lower:.6}"),
        format!("upper:{upper:.6}"),
        format!("margin:{margin:.6}"),
        format!("level:{level:.6}"),
    ];
    let report = vec![
        ReportMetric::PairedDifference {
            estimate,
            lower,
            upper,
            level,
            seed,
            resamples,
        },
        mcnemar(&differences),
    ];
    let decision = if lower >= -margin {
        RuleDecision::Supported
    } else if upper < -margin {
        RuleDecision::Contradicted
    } else {
        RuleDecision::Unresolved {
            missing: vec!["a decisive paired difference".into()],
        }
    };
    RuleEvaluation {
        decision,
        basis,
        report,
    }
}

/// A paired bootstrap over tasks: each resample draws whole task pairs with
/// replacement, preserving the dependence between an arm's two observations.
fn paired_bootstrap(differences: &[f64], seed: u64, resamples: u32, level: f64) -> (f64, f64, f64) {
    let count = differences.len();
    let estimate = differences.iter().sum::<f64>() / count as f64;

    let mut rng = SplitMix64::new(seed);
    let mut means = Vec::with_capacity(resamples as usize);
    for _ in 0..resamples {
        let mut total = 0.0;
        for _ in 0..count {
            total += differences[rng.next_index(count)];
        }
        means.push(total / count as f64);
    }
    means.sort_by(|left, right| left.partial_cmp(right).expect("bootstrap means are finite"));
    let lower = quantile(&means, 1.0 - level);
    let upper = quantile(&means, level);
    (estimate, lower, upper)
}

/// The exact two-sided McNemar test on the tasks that did better in one arm, reported but never deciding.
fn mcnemar(differences: &[f64]) -> ReportMetric {
    let baseline_only = differences.iter().filter(|d| **d < 0.0).count() as u64;
    let candidate_only = differences.iter().filter(|d| **d > 0.0).count() as u64;
    let n = baseline_only + candidate_only;
    let p_value = if n == 0 {
        1.0
    } else {
        let log_factorials = log_factorials(n as usize);
        let log_two = std::f64::consts::LN_2;
        let tail = (0..=baseline_only.min(candidate_only))
            .map(|k| {
                (log_factorials[n as usize]
                    - log_factorials[k as usize]
                    - log_factorials[(n - k) as usize]
                    - n as f64 * log_two)
                    .exp()
            })
            .sum::<f64>();
        (2.0 * tail).min(1.0)
    };
    ReportMetric::Mcnemar {
        baseline_only,
        candidate_only,
        p_value,
    }
}

fn log_factorials(max: usize) -> Vec<f64> {
    let mut table = Vec::with_capacity(max + 1);
    table.push(0.0);
    for value in 1..=max {
        table.push(table[value - 1] + (value as f64).ln());
    }
    table
}

/// Linear-interpolated quantile of an ascending slice.
fn quantile(sorted: &[f64], probability: f64) -> f64 {
    if sorted.is_empty() {
        return f64::NAN;
    }
    let position = probability * (sorted.len() - 1) as f64;
    let lower = position.floor() as usize;
    let upper = position.ceil() as usize;
    if lower == upper {
        sorted[lower]
    } else {
        sorted[lower] + (sorted[upper] - sorted[lower]) * (position - lower as f64)
    }
}

fn evaluate_static(max: f64, baseline: Option<f64>, candidate: Option<f64>) -> RuleEvaluation {
    let (Some(baseline), Some(candidate)) = (baseline, candidate) else {
        let mut missing = Vec::new();
        if baseline.is_none() {
            missing.push("baseline measurement".into());
        }
        if candidate.is_none() {
            missing.push("candidate measurement".into());
        }
        return unresolved(missing);
    };
    if !baseline.is_finite() || !candidate.is_finite() {
        return unresolved(vec!["finite measurements".into()]);
    }
    if baseline <= 0.0 {
        return unresolved(vec!["a nonzero baseline measurement".into()]);
    }
    let ratio = candidate / baseline;
    let decision = if ratio <= max {
        RuleDecision::Supported
    } else {
        RuleDecision::Contradicted
    };
    RuleEvaluation {
        decision,
        basis: vec![
            format!("baseline:{baseline:.6}"),
            format!("candidate:{candidate:.6}"),
            format!("ratio:{ratio:.6}"),
            format!("max:{max:.6}"),
        ],
        report: vec![ReportMetric::StaticRatio { ratio }],
    }
}

fn evaluate_regression(min_passes: u32, repeats: u32, tasks: &[RegressionTask]) -> RuleEvaluation {
    if tasks.is_empty() {
        return unresolved(vec!["regression tasks".into()]);
    }
    let mut missing = Vec::new();
    let mut failing = Vec::new();
    let mut basis = vec![
        format!("tasks:{}", tasks.len()),
        format!("min_passes:{min_passes}"),
        format!("repeats:{repeats}"),
    ];
    for task in tasks {
        let (Some(passes), Some(task_repeats)) = (task.passes, task.repeats) else {
            missing.push(format!("task {} rounds", task.task_id));
            continue;
        };
        if task_repeats != repeats {
            missing.push(format!(
                "task {} recorded {task_repeats} repeats, frozen rule requires {repeats}",
                task.task_id
            ));
            continue;
        }
        if passes > task_repeats {
            missing.push(format!(
                "task {} records {passes} passes over {task_repeats} repeats",
                task.task_id
            ));
            continue;
        }
        basis.push(format!("task:{}:passes={passes}", task.task_id));
        if passes < min_passes {
            failing.push(task.task_id.clone());
        }
    }
    if !missing.is_empty() {
        return unresolved(missing);
    }
    let decision = if failing.is_empty() {
        RuleDecision::Supported
    } else {
        basis.push(format!("failing_tasks:{}", failing.join(",")));
        RuleDecision::Contradicted
    };
    RuleEvaluation {
        decision,
        basis,
        report: Vec::new(),
    }
}

fn evaluate_reference(
    source_sha256: &str,
    quote: Option<&str>,
    document: Option<&[u8]>,
) -> RuleEvaluation {
    let mut missing = Vec::new();
    let quote = match quote {
        Some(quote) if !quote.trim().is_empty() => Some(quote),
        _ => {
            missing.push("a quoted clause".into());
            None
        }
    };
    if document.is_none() {
        missing.push("the source document".into());
    }
    if !missing.is_empty() {
        return unresolved(missing);
    }
    let quote = quote.expect("checked above");
    let document = document.expect("checked above");
    // The rule hashes the document it was given, so the quote it finds and the
    // digest it compares describe the same bytes. The pinned digest cannot be
    // satisfied by a different document.
    let observed_sha256 = sha256_hex(document);
    let digest_matches = observed_sha256 == source_sha256;
    let quote_present = contains_bytes(document, quote.as_bytes());
    let decision = if digest_matches && quote_present {
        RuleDecision::Supported
    } else {
        RuleDecision::Contradicted
    };
    RuleEvaluation {
        decision,
        basis: vec![
            format!("source_sha256:{source_sha256}"),
            format!("observed_sha256:{observed_sha256}"),
            format!(
                "digest:{}",
                if digest_matches { "match" } else { "mismatch" }
            ),
            format!("quote:{}", if quote_present { "present" } else { "absent" }),
        ],
        report: Vec::new(),
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;

    use sha2::{Digest, Sha256};

    let digest = Sha256::digest(bytes);
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        write!(&mut hex, "{byte:02x}").expect("writing to a String cannot fail");
    }
    hex
}

fn contains_bytes(haystack: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty()
        && haystack
            .windows(needle.len())
            .any(|window| window == needle)
}

fn evaluate_fields(required: &[String], document: Option<&Value>) -> RuleEvaluation {
    let Some(document) = document else {
        return unresolved(vec!["observed document".into()]);
    };
    let mut missing = Vec::new();
    for field in required {
        if !has_field(document, field) {
            missing.push(field.clone());
        }
    }
    let decision = if missing.is_empty() {
        RuleDecision::Supported
    } else {
        RuleDecision::Contradicted
    };
    let mut basis = vec![format!("required:{}", required.len())];
    if !missing.is_empty() {
        basis.push(format!("missing:{}", missing.join(",")));
    }
    RuleEvaluation {
        decision,
        basis,
        report: Vec::new(),
    }
}

/// A dotted path names a nested field. A null value is not present; an empty
/// string is a present value.
fn has_field(document: &Value, path: &str) -> bool {
    let mut current = document;
    for segment in path.split('.') {
        let Some(next) = current.get(segment) else {
            return false;
        };
        current = next;
    }
    !current.is_null()
}

fn evaluate_human(reviewer: &str, judgment: Option<&HumanJudgment>) -> RuleEvaluation {
    let Some(judgment) = judgment else {
        return unresolved(vec![format!("declared reviewer judgment from {reviewer}")]);
    };
    if judgment.reviewer != reviewer {
        return unresolved(vec![format!(
            "judgment from declared reviewer {reviewer}, got {}",
            judgment.reviewer
        )]);
    }
    RuleEvaluation {
        decision: judgment.decision.clone(),
        basis: vec![
            format!("reviewer:{reviewer}"),
            format!("judgment:{}", decision_name(&judgment.decision)),
        ],
        report: Vec::new(),
    }
}

fn decision_name(decision: &RuleDecision) -> &'static str {
    match decision {
        RuleDecision::Supported => "supported",
        RuleDecision::Contradicted => "contradicted",
        RuleDecision::Unresolved { .. } => "unresolved",
    }
}

/// A small deterministic generator so a recorded seed reproduces the same
/// bootstrap on every host. SplitMix64 is used only for resampling.
struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.state;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^ (mixed >> 31)
    }

    fn next_index(&mut self, bound: usize) -> usize {
        (self.next_u64() % bound as u64) as usize
    }
}
