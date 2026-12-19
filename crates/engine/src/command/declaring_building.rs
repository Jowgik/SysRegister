//! A declaring command built step by step.

use crate::command::declare::Declare;
use crate::command::declaring_command::DeclaringCommand;
use crate::command::end::End;

impl DeclaringCommand {
    /// The command declares this: it is declared by this transaction, under its trigger, and by nothing else.
    #[must_use]
    pub fn declaring(mut self, declaration: Declare) -> Self {
        self.content.declarations.push(declaration);
        self
    }

    /// The command ends the declaration `ending` names: a new row names it, and nothing is changed.
    #[must_use]
    pub fn ending(mut self, ending: End) -> Self {
        self.content.endings.push(ending);
        self
    }
}
