//! What came of holding an act's facts to the wall's declarations.

use crate::cause::Cause;
use crate::declaration::fact::CheckedFacts;

/// What came of holding the facts of a trigger, an action or a transaction to the wall's declarations.
#[derive(Debug, Clone)]
pub enum Admitted {
    /// Every fact passed its declaration's check (none, when none was stated).
    Checked(CheckedFacts),
    /// A fact broke its declaration; this is the cause that refuses.
    Refused(Cause),
}
