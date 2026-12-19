//! Whether one side of zero is allowed.

use crate::refusal::Refusal;
use base::leaf::Field;

/// One side of rule 4, declared by a record unit at its start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Permit {
    /// The unit may go to this side of zero.
    Allowed,
    /// The unit may not.
    Refused,
}

// Each permit's number, as the store and a body hold it: given once, read back by `from_number`, one match.
base::numbered!(Permit, number, Refusal::PermitUnknown, Allowed = 1, Refused = 2);

impl Permit {
    /// The permit as a field of a leaf: its number, as the store holds it, so the case is written once, by its table, and no yes or
    /// no stands for it: the one encoding of a permit in a hash.
    #[must_use]
    pub const fn field(&self) -> Field<'static> {
        Field::Int(self.number())
    }
}
