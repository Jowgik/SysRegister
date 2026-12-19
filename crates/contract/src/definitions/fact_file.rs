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
}

impl FactFile {
    /// The mark the kind gives the fact.
    pub(super) const fn mark(&self) -> Sensitivity {
        if self.sensitive { Sensitivity::Sensitive } else { Sensitivity::NotSensitive }
    }
}
