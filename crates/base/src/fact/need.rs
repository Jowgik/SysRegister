//! Whether a start must state a fact.

use crate::refusal::Refusal;

/// Whether a start must state a fact of a declared attribute (JG314) or may leave it out: a case of every fact declaration,
/// numbered once here, so the store, the codec and the leaf hold its number and no flag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Need {
    /// A start may state no fact of the attribute.
    Optional,
    /// A start that states no fact of the attribute is refused.
    Required,
}

crate::numbered!(Need, number, Refusal::NeedUnknown | SentNeedUnknown, Optional = 1, Required = 2);
