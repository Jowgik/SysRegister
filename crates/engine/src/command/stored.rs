//! The stored envelope of a command whose personal values are sealed.

use crate::command::unparsed::Unparsed;
use crate::command::whole::Command;
use crate::command::written::Written;

/// A command stored with its personal values sealed: its original signed hash, the one its trigger signed, and the exact bytes
/// the command row holds, envelope included. Made only by the sealed encoder and by the decoder that reads that envelope, so a
/// replay checks the trigger against what was signed and writes the stored command back unchanged without sealing plaintext
/// again (design.md section 9; founder-rulings.md, 2026-11-29: "confirmed").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stored {
    hash: [u8; 32],
    bytes: Vec<u8>,
}

impl Stored {
    /// The sealed command stored as `bytes`, whose original signed hash is `hash`.
    #[must_use]
    pub(crate) const fn new(hash: [u8; 32], bytes: Vec<u8>) -> Self {
        Self { hash, bytes }
    }

    /// The hash the original command's trigger signed.
    #[must_use]
    pub(crate) const fn hash(&self) -> [u8; 32] {
        self.hash
    }

    /// The exact stored bytes, envelope included.
    #[must_use]
    pub(crate) fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

impl Command {
    /// The stored envelope this command was decoded from, or none for a command made in Rust or parsed from a fresh body.
    #[must_use]
    pub(crate) const fn stored(&self) -> Option<&Stored> {
        match &self.stored {
            Some(stored) => Some(stored),
            None => None,
        }
    }

    /// This command carrying the stored envelope it was decoded from, kept for its proof hash and its command row.
    #[must_use]
    pub(crate) fn with_stored(mut self, stored: Stored) -> Self {
        self.stored = Some(stored);
        self
    }
}

impl Unparsed {
    /// The stored envelope this written command was decoded from, or none for a body that arrived fresh.
    #[must_use]
    pub(crate) const fn stored(&self) -> Option<&Stored> {
        match &self.stored {
            Some(stored) => Some(stored),
            None => None,
        }
    }

    /// This written command carrying the stored envelope it was decoded from, kept for its proof hash and its command row.
    #[must_use]
    pub(crate) fn with_stored(mut self, stored: Stored) -> Self {
        self.stored = Some(stored);
        self
    }
}

impl Written {
    /// The stored envelope this parsed written command came from, or none for a fresh body.
    #[must_use]
    pub(crate) const fn stored(&self) -> Option<&Stored> {
        match &self.stored {
            Some(stored) => Some(stored),
            None => None,
        }
    }

    /// This written command carrying the stored envelope `stored`, if any.
    #[must_use]
    pub(crate) fn with_stored(mut self, stored: Option<Stored>) -> Self {
        self.stored = stored;
        self
    }
}
