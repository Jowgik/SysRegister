//! The hash of a command's body.

use crate::command::unparsed::Unparsed;
use crate::command::written::Written;
use base::leaf::{Domain, Field};
use base::refusal::Refusal as UnitRefusal;

/// The tag that names the encoding of a body's hash, so a body's hash can never be read as a command's (`COMMAND_TAG`).
const BODY_TAG: &str = "jowgik.body.hash.1";

impl Written {
    /// The hash the claim signs: the leaf of the body's exact bytes under its own tag, or the stored envelope's original hash when
    /// this written command was decoded from one.
    ///
    /// # Errors
    /// `FieldTooLong` when the body is longer than a leaf holds.
    pub fn hash(&self) -> Result<[u8; 32], UnitRefusal> {
        if let Some(stored) = self.stored() {
            return Ok(stored.hash());
        }
        Self::hash_of(&self.body)
    }

    /// The hash a claim signs for the body `body`: what a client signs before it sends the body.
    ///
    /// # Errors
    /// `FieldTooLong` when the body is longer than a leaf holds.
    pub fn hash_of(body: &[u8]) -> Result<[u8; 32], UnitRefusal> {
        Domain::Command.leaf(&[Field::Text(BODY_TAG.into()), Field::Bytes(body.into())])
    }
}

impl Unparsed {
    /// The hash the claim signs: the leaf of the body's exact bytes under its own tag (`Written::hash_of`), or the stored
    /// envelope's original hash when this written command was decoded from one.
    ///
    /// # Errors
    /// `FieldTooLong` when the body is longer than a leaf holds.
    pub fn hash(&self) -> Result<[u8; 32], UnitRefusal> {
        if let Some(stored) = self.stored() {
            return Ok(stored.hash());
        }
        Written::hash_of(&self.body)
    }
}
