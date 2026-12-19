//! Whether a fact is asserted or taken back.

use crate::refusal::Refusal;
use base::leaf::Field;

/// Whether a transaction states a fact or takes it back. A retraction is a row of its own: nothing is removed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stance {
    /// The fact holds from this transaction.
    Assert,
    /// The fact is taken back by this transaction.
    Retract,
}

// Each stance's number, as the store and a body hold it: given once, read back by `from_number`, one match.
base::numbered!(Stance, number, Refusal::StanceUnknown, Assert = 1, Retract = 2);

impl Stance {
    /// The stance as a field of a leaf: its number, as the store holds it, so the case is written once, by its table, and no yes or
    /// no stands for it: the one encoding of a stance in a hash.
    #[must_use]
    pub const fn field(&self) -> Field<'static> {
        Field::Int(self.number())
    }
}
