//! Says whether a standing holds the units of a unique mark by value.

use crate::kind_rules::act_plan::marked::Marked;

/// Whether a standing holds the units of a unique mark by the value each states (`Standing::indexed`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Indexed<'a> {
    /// It does: the units that hold a value are a keyed read.
    ByValue(&'a Marked),
    /// It does not, so every unit of the declaration is read. These are the cases:
    ///
    /// - the attribute is sensitive: the standing holds each value sealed under a key of its own, so equal values are unequal bytes,
    ///   and a value that cannot be opened must refuse the act;
    /// - the act carries the version that declares the mark, or that compares it otherwise: the standing holds the units by the
    ///   version in force before the act;
    /// - the declaration has no unit yet, or the standing is one that holds no index.
    EveryUnit,
}
