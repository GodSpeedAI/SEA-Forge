//! Machine-readable and human-readable doctor reports.
//!
//! Exit status is the gate a script reads: `0` healthy, `1` degraded, `2`
//! broken. The same code is repeated in the JSON (`exit_code`) so a captured
//! report explains the status it was emitted with.

use serde::Serialize;
use serde_json::Value;

/// Ordered by severity: the worst check decides the Cell's state.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Ok,
    Degraded,
    Broken,
}

impl Status {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Degraded => "degraded",
            Self::Broken => "broken",
        }
    }

    pub const fn exit_code(self) -> u8 {
        match self {
            Self::Ok => 0,
            Self::Degraded => 1,
            Self::Broken => 2,
        }
    }
}

/// One named diagnostic. `details` carries structured facts (paths, modes,
/// uid/gid, names and booleans) and never key material.
#[derive(Clone, Debug, Serialize)]
pub struct Check {
    pub id: &'static str,
    pub status: Status,
    pub summary: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<Value>,
}

impl Check {
    pub fn new(
        id: &'static str,
        status: Status,
        summary: impl Into<String>,
        details: Value,
    ) -> Self {
        Self {
            id,
            status,
            summary: summary.into(),
            details: Some(details),
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Report {
    /// Stable schema identifier for machine consumers.
    pub schema: &'static str,
    /// Emitted from the system clock at report time.
    pub generated_at: String,
    pub cell_root: String,
    pub status: Status,
    pub exit_code: u8,
    pub checks: Vec<Check>,
}

impl Report {
    pub fn new(cell_root: String, checks: Vec<Check>) -> Self {
        let status = checks
            .iter()
            .map(|check| check.status)
            .max()
            .unwrap_or(Status::Ok);
        Self {
            schema: "godspeed.doctor.v1",
            generated_at: now_rfc3339(),
            cell_root,
            status,
            exit_code: status.exit_code(),
            checks,
        }
    }
}

fn now_rfc3339() -> String {
    let now = time::OffsetDateTime::now_utc();
    now.format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_else(|_| format!("{}.000000000Z", now.unix_timestamp()))
}

/// Human-readable rendering. The text deliberately carries the same facts as
/// the JSON but no `details` blob: every summary is self-contained.
pub fn render_human(report: &Report) -> String {
    use std::fmt::Write as _;

    let mut text = String::new();
    let _ = writeln!(
        text,
        "godspeed doctor: {} (exit {})",
        report.status.as_str(),
        report.exit_code
    );
    let _ = writeln!(text, "cell: {}", report.cell_root);
    let _ = writeln!(text, "generated: {}", report.generated_at);
    text.push('\n');
    for check in &report.checks {
        let _ = writeln!(
            text,
            "[{:<8}] {:<18} {}",
            check.status.as_str(),
            check.id,
            check.summary
        );
    }
    text
}
