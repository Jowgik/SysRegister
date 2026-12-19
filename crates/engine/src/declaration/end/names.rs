//! Which standing declaration an end names.

use super::declared::Declared;
use super::ended::Ended;
use super::ending::Ending;
use crate::declaration::refusal::Refusal;
use base::id::Uuid;
use std::collections::BTreeMap;

impl Ending {
    /// The declaration this end names, held by its (transaction, line) and read by one get (`declared`), if it is of `wall` and
    /// no end of `ended`, keyed the same way, names it.
    ///
    /// # Errors
    /// `DeclarationUnknown` when `declared` holds no row of `wall`; `DeclarationEnded` when an end already names it.
    pub fn names<'r, D: Declared, E: Ended>(&self, wall: Uuid, declared: Option<&'r D>, ended: &BTreeMap<Self, E>) -> Result<&'r D, Refusal> {
        let row = declared.filter(|row| row.wall() == wall).ok_or(Refusal::DeclarationUnknown)?;
        if ended.get(self).is_some_and(|end| end.wall() == wall) { Err(Refusal::DeclarationEnded) } else { Ok(row) }
    }
}
