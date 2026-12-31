//! Is one fact of a kind as the file writes it.

use crate::definitions::limits_file::LimitsFile;
use serde::Deserialize;
use unit::records::Sensitivity;

/// One fact of a kind as the file writes it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FactFile {
    pub(super) name: String,
    pub(super) sensitive: bool,
    pub(super) required: bool,
    pub(super) limits: LimitsFile,
    /// The comparison the fact is held unique by, when the kind declares it unique: `"exact"` or `"ignoring_case"`. Absent, the
    /// fact is not unique (design.md 4.3; founder-rulings.md, 2026-11-29, "B").
    pub(super) unique: Option<String>,
    /// Whether the fact is marked fixed (write once): after a unit first asserts it, no later change or retract is allowed.
    /// Absent, the fact is not fixed.
    pub(super) fixed: Option<bool>,
    /// Whether the fact is the kind's business date: one required time fact marked by the kind, read by the business-date as-of
    /// read and compared with the act's time by a rule (docs/design/business-date.md; founder-rulings.md, 2026-11-29, "C1").
    pub(super) business_date: Option<bool>,
}

impl FactFile {
    /// The mark the kind gives the fact.
    pub(super) const fn mark(&self) -> Sensitivity {
        if self.sensitive { Sensitivity::Sensitive } else { Sensitivity::NotSensitive }
    }

    /// Whether the fact is marked fixed (write once).
    pub(super) const fn is_fixed(&self) -> bool {
        matches!(self.fixed, Some(true))
    }

    /// Whether the fact is the kind's business date.
    pub(super) const fn is_business_date(&self) -> bool {
        matches!(self.business_date, Some(true))
    }
}
