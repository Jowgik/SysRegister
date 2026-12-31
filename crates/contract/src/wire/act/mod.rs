//! Is an act as it goes to the writer.

pub mod body;
mod parsing;
mod second_factor;

use crate::wire::factor::second::Second;
use engine::command::{Command, Sent};

/// An act: the command as it is sent to the writer, and the second factor a live key's act carries.
#[derive(Debug)]
pub struct Act {
    /// The command: the engine's stored bytes read back, or the developer's body and its claim, which the front does not read.
    command: Sent,
    /// The portal's word on a second factor, or that none was sent.
    factor: Second,
}

impl Act {
    /// The act of a command already read, with no second factor: a deploy's acts are declarations and moves, which a live key needs
    /// none for.
    #[must_use]
    pub fn of_command(command: Command) -> Self {
        Self { command: Sent::from(command), factor: Second::Absent }
    }

    /// The command.
    #[must_use]
    pub const fn command(&self) -> &Sent {
        &self.command
    }

    /// The command and the second factor, as the writer and the factor's check take them.
    #[must_use]
    pub fn into_parts(self) -> (Sent, Second) {
        (self.command, self.factor)
    }
}
