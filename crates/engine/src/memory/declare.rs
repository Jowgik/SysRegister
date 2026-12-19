//! Makes the rows of an act that declares.

use super::whole::Memory;
use crate::command::Content;
use crate::declaration::Declarations;
use crate::halt::Halt;

impl Memory {
    /// Every row an act that declares or ends writes (`Declared::declare`), an end held to the current assertions of its
    /// attribute (JG057) and to a holding in its measure (JG070) as memory holds them.
    ///
    /// # Errors
    /// The refusals of `Declared::declare`.
    pub(crate) fn declare(&self, by: &transaction::Header<crate::cause::Cause, base::mark::Lent>, command: &Content) -> Result<Declarations, Halt> {
        self.declared.declare(
            by,
            command,
            |attribute| {
                let units = self.stating.get(&attribute).into_iter().flatten();
                units.filter_map(|unit| self.facts.get(&(*unit, attribute))).filter(|row| matches!(row.stance(), record::fact::Stance::Assert)).cloned().collect()
            },
            |measure| self.measured.get(&measure).cloned().into_iter().collect(),
        )
    }
}
