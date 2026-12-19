//! Is the second factor an act carries, or none.

use crate::wire::factor::Factor;

/// The second factor an act carries: the portal's word, or none.
#[derive(Debug)]
pub enum Second {
    /// The portal's word on a second factor, not yet proven.
    Given(Box<Factor>),
    /// None was sent.
    Absent,
}
