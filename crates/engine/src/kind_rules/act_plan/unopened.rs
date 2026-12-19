//! Says why a standing could not open a sealed value a rule reads.

use crate::cause::Cause;

/// Why a standing could not open a sealed value a rule reads (`Stated::Sealed`, `Standing::opened_facts_of`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unopened {
    /// The key service holds no key for the value: it was erased (design.md section 10, brief.md promise 11), or never drawn.
    Erased,
    /// The value's key was refused, its tag does not hold, its bytes are no sealed value or its plaintext is no value of the type its
    /// attribute declares: the value cannot be read, and is never judged as if it were.
    Unreadable,
}

impl Unopened {
    /// The cause an act is refused with when a value it reads cannot be opened.
    #[must_use]
    pub const fn cause(self) -> Cause {
        match self {
            Self::Erased => Cause::Held(crate::cause::Held::ValueErased),
            Self::Unreadable => Cause::Held(crate::cause::Held::ValueUnreadable),
        }
    }
}
