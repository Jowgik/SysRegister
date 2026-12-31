//! Makes the declarations the engine holds for a wall.

use super::whole::Memory;
use crate::declaration::fact::FactDeclarationRow;
use crate::kind_rules::carried::Carried;
use crate::kind_rules::ending::KindEnd;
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
        let carried = Carried::built_in(wall, record::line::FIRST)?;
        // The lines of a kind's end follow those of a carried version.
        let mut next = record::line::FIRST;
        for _row in &carried {
            let _taken = record::line::take(&mut next)?;
        }
        let ending = KindEnd::built_in(wall, next)?;
        Ok(carried.into_iter().chain(ending).map(|row| (row.declaration().attribute(), row)).collect())
    }
}
