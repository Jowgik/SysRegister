//! The values a text fact may take.

use crate::recorded::fault::Fault;
use std::collections::BTreeSet;

/// The values a text fact may take: any its format and length admit, or only the ones the declaration states, held keyed so a
/// fact is checked by a keyed read and never by a search.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Choices {
    /// Any value the format and the length admit.
    Any,
    /// Only these values, at least one, each once.
    Only(BTreeSet<String>),
}

// The case number a stored text declaration writes for its allowed values: one table, read back by `from_number`.
base::numbered!(data Choices, number, ChoicesCase, Fault::CaseUnknown | SentCaseUnknown, Choices::Any = 1 as Any, Choices::Only(_) = 2 as Only);
