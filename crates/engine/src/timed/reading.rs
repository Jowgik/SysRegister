//! What a firing read of its unit.

use base::fact::FactValue;
use std::collections::BTreeMap;

/// What a firing read of its unit: a fact for each source of its call, by the call's parameter, or that the unit lacks one. A
/// unit that lacks a fact is a case, not a refusal: the one refusal of it is `Timed::admit`'s `FactMissing`, met when the act is
/// written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reading {
    /// The unit states every fact the call names.
    Read(BTreeMap<String, FactValue>),
    /// The unit lacks a fact the call names.
    Missing,
}
