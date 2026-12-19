//! Is a wall's founding act with its first key.

pub mod key_body;
mod parsing;

use base::id::Uuid;
use engine::command::Command;
use trigger::key::PublicKey;

/// A founding: the founding act and its first public key.
#[derive(Debug)]
pub struct Founding {
    /// The first agent's signed founding act.
    command: Command,
    /// The wall's first origin key.
    key: PublicKey,
}

impl Founding {
    /// The signed founding act.
    #[must_use]
    pub const fn command(&self) -> &Command {
        &self.command
    }

    /// The first key's id.
    #[must_use]
    pub const fn key_id(&self) -> Uuid {
        self.key.id()
    }

    /// The founding of a wall the front founds itself: its founding act, signed by the product's keeper (`keeper`), and that key's public half.
    #[must_use]
    pub const fn made(command: Command, key: PublicKey) -> Self {
        Self { command, key }
    }

    /// The first key and the founding act, as the engine's `Walls::found` takes them.
    #[must_use]
    pub fn into_parts(self) -> (PublicKey, Command) {
        (self.key, self.command)
    }
}
