//! Makes the declarations the engine holds for a wall.

use super::whole::Memory;
use crate::declaration::fact::FactDeclarationRow;
use crate::kind_rules::carried::Carried;
use crate::refusal::Refusal;
use base::id::Uuid;
use base::mark::Read;
use std::collections::BTreeMap;

impl Memory {
    /// The declarations the engine holds for `wall` with no act of their own, numbered from line 1.
    ///
    /// # Errors
    /// The record unit's refusal of a line or the declaration's of a limit: none for these constants.
    pub(super) fn built_in_of(wall: Uuid) -> Result<BTreeMap<Uuid, FactDeclarationRow<Read>>, Refusal> {
        Ok(Carried::built_in(wall, record::line::FIRST)?.into_iter().map(|row| (row.declaration().attribute(), row)).collect())
    }
}
