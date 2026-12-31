//! Opens a stored command's sealed personal values for the writer's planning.

use super::applying::Applying;
use crate::command::bytes::Marks;
use crate::command::Command;
use crate::keys::WrapKey;
use crate::refusal::Refusal;

impl Applying {
    /// The command the writer plans: a stored command's sealed personal values opened from their stored copies under the wall's
    /// wrap key, or the command as it arrived when it holds no stored envelope.
    ///
    /// # Errors
    /// As `Command::opened`.
    pub(super) fn planning(&self, command: &Command, wrap: &WrapKey) -> Result<Command, Refusal> {
        let marks = Marks::of(self.memory.kinds());
        let wall = self.wall;
        command.opened(wrap, &marks, &|attribute| self.memory.fact_type(wall, attribute))
    }
}
